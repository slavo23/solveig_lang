//! Function, closure, constructor, and builtin invocation support.
//! Dispatch delegates call setup here when bytecode applies runtime values.

use super::*;
use crate::builtins::{self, VmCtx};
use crate::bytecode::{BytecodeProgram, ChunkKind};
use crate::heap::{BoundPrefix, HeapObject, PayloadRef, PayloadStore};
use crate::values::{Continuation, Value};

impl Interpreter<'_> {
    #[inline(always)]
    pub(super) fn push(&mut self, val: Value) {
        self.stack.push(val);
    }

    #[inline(always)]
    pub(super) fn pop(&mut self) -> Value {
        self.stack
            .pop()
            .unwrap_or_else(|| solveig_base::ice!("verified bytecode exhausted the VM stack"))
    }

    #[inline(always)]
    pub(super) fn pop_int(&mut self) -> Result<i64, RuntimeError> {
        match self.pop() {
            Value::Int(n) => Ok(n),
            value => Err(RuntimeError::invalid_bytecode_value(format!(
                "integer operation received {value:?}"
            ))),
        }
    }

    #[inline(always)]
    pub(super) fn load_int(&self, slot: u16) -> Result<i64, RuntimeError> {
        match self.load(slot) {
            Value::Int(n) => Ok(n),
            value => Err(RuntimeError::invalid_bytecode_value(format!(
                "integer operation loaded {value:?} from local {slot}"
            ))),
        }
    }

    #[inline]
    pub(super) fn pop_payload(&mut self, n: usize) -> Result<PayloadRef, RuntimeError> {
        self.ensure_single_managed_payload(n)?;
        Ok(self
            .heap
            .alloc_payload_from_stack_tail(&mut self.process.stack, n))
    }

    #[inline]
    pub(super) fn bool_value(&self, b: bool) -> Value {
        if b {
            self.bools.true_val
        } else {
            self.bools.false_val
        }
    }

    #[inline(always)]
    pub(super) fn load(&self, slot: u16) -> Value {
        *self
            .stack
            .get(self.frame_base + slot as usize)
            .unwrap_or_else(|| solveig_base::ice!("verified local slot escaped its VM frame"))
    }

    #[inline(always)]
    pub(super) fn store(&mut self, slot: u16, val: Value) {
        let index = self.frame_base + slot as usize;
        *self
            .stack
            .get_mut(index)
            .unwrap_or_else(|| solveig_base::ice!("verified local slot escaped its VM frame")) =
            val;
    }

    #[inline(always)]
    fn stack_value_at(&self, index: usize) -> Value {
        *self
            .stack
            .get(index)
            .expect("ICE: VM stack read index out of bounds")
    }

    #[inline(always)]
    fn set_stack_value_at(&mut self, index: usize, value: Value) {
        *self
            .stack
            .get_mut(index)
            .expect("ICE: VM stack write index out of bounds") = value;
    }

    pub(super) fn ensure_slots(&mut self, count: usize) {
        let needed = self.frame_base + count;
        if self.stack.len() < needed {
            self.stack.resize(needed, Value::Unit);
        }
    }

    #[inline]
    pub(super) fn push_caller_continuation(&mut self) {
        let continuation = Continuation::CallerFrame {
            chunk: self.chunk,
            pc: self.pc,
            frame_base: self.frame_base,
        };
        self.continuations.push(continuation);
    }

    /// Claims a thunk eagerly and parks a process that reaches another
    /// process's claim.
    ///
    /// This follows Marlow, Peyton Jones, and Singh, "Runtime Support for
    /// Multicore Haskell" (ICFP 2009), sections 8 and 8.1: the evaluating
    /// owner publishes once, while colliding processes wait for that update.
    pub(super) fn start_global_eval(
        &mut self,
        program: &BytecodeProgram,
        index: usize,
        continuation: Continuation,
    ) -> Result<GlobalEval, RuntimeError> {
        let process_id = self.process.id;
        let Some(global_slot) = self.globals.get_mut(index) else {
            solveig_base::ice!("global index {index} out of bounds");
        };
        let thunk_chunk = match global_slot {
            GlobalSlot::Evaluated(value) => return Ok(GlobalEval::Evaluated(*value)),
            GlobalSlot::Failed(error) => return Err(error.clone()),
            GlobalSlot::Evaluating { owner, .. } if *owner == process_id => {
                let name = program
                    .globals
                    .get(index)
                    .map_or("<unknown>", |global| global.name.as_str());
                return Err(RuntimeError::cyclic_global(name));
            }
            GlobalSlot::Evaluating { waiters, .. } => {
                waiters.push(process_id);
                self.process.status =
                    ProcStatus::Blocked(BlockReason::Blackhole(GlobalIndex(index)));
                return Ok(GlobalEval::Blocked);
            }
            GlobalSlot::Thunk { chunk } => *chunk,
        };

        *global_slot = GlobalSlot::Evaluating {
            owner: process_id,
            waiters: Vec::new(),
        };
        self.continuations.push(continuation);
        self.enter_thunk(program, thunk_chunk);
        Ok(GlobalEval::Entered)
    }

    pub(super) fn enter_thunk(&mut self, program: &BytecodeProgram, chunk_id: usize) {
        let meta = program.chunk(chunk_id);
        self.chunk = chunk_id;
        self.pc = 0;
        self.frame_base = self.stack.len();
        let frame_end = self.frame_base + meta.slot_count as usize;
        self.stack.resize(frame_end, Value::Unit);
    }

    #[inline(always)]
    pub(super) fn begin_frame(
        &mut self,
        program: &BytecodeProgram,
        mode: InvokeMode,
        chunk_id: usize,
        arg_count: usize,
    ) {
        let slot_count = program.chunk(chunk_id).slot_count as usize;
        let args_start = self.stack.len() - arg_count;

        match mode {
            InvokeMode::Call | InvokeMode::HaltCall => {
                if matches!(mode, InvokeMode::HaltCall) {
                    self.continuations.push(Continuation::Halt);
                } else {
                    self.push_caller_continuation();
                }
                self.chunk = chunk_id;
                self.pc = 0;
                self.frame_base = args_start;
            }
            InvokeMode::TailCall => {
                if args_start != self.frame_base {
                    for i in 0..arg_count {
                        let value = self.stack_value_at(args_start + i);
                        self.set_stack_value_at(self.frame_base + i, value);
                    }
                }

                let frame_end = self.frame_base + arg_count;
                self.stack.truncate(frame_end);
                self.chunk = chunk_id;
                self.pc = 0;
            }
        }

        self.ensure_slots(slot_count);
    }

    #[inline(always)]
    pub(super) fn prepend_bound_prefix(&mut self, bound: BoundPrefix, arg_count: usize) {
        if bound.is_empty() {
            return;
        }

        let prefix_len = bound.total_len();
        let Some(owner) = bound.owner else {
            solveig_base::ice!("non-empty bound prefix has no owning heap object");
        };

        for i in (0..arg_count).rev() {
            let value = self.stack_value_at(self.frame_base + i);
            self.set_stack_value_at(self.frame_base + prefix_len + i, value);
        }

        let frame_base = self.frame_base;
        let (heap, stack) = (&*self.heap, &mut self.process.stack);

        if !bound.captures.is_empty() {
            heap.copy_payload_to_stack(owner, bound.captures, stack, frame_base);
        }

        if !bound.applied_args.is_empty() {
            heap.copy_payload_to_stack(
                owner,
                bound.applied_args,
                stack,
                frame_base + bound.captures.len(),
            );
        }
    }

    #[inline(always)]
    pub(super) fn enter_function(
        &mut self,
        program: &BytecodeProgram,
        mode: InvokeMode,
        chunk_id: usize,
        bound: BoundPrefix,
        arg_count: usize,
    ) {
        self.begin_frame(program, mode, chunk_id, arg_count);
        self.prepend_bound_prefix(bound, arg_count);
    }

    #[inline(always)]
    pub(super) fn enter_known_function(
        &mut self,
        program: &BytecodeProgram,
        mode: InvokeMode,
        chunk_id: usize,
        arg_count: usize,
    ) {
        self.enter_function(program, mode, chunk_id, BoundPrefix::EMPTY, arg_count);
    }

    pub(super) fn invoke_known_function(
        &mut self,
        program: &BytecodeProgram,
        mode: InvokeMode,
        chunk_id: usize,
        arg_count: usize,
    ) -> Result<Option<Value>, RuntimeError> {
        let (capture_count, arity) = chunk_function_shape(program, chunk_id);

        if capture_count != 0 {
            solveig_base::ice!(
                "known call to captured function chunk {chunk_id} (captures {capture_count}, arity {arity})"
            );
        }

        if arg_count == arity {
            self.enter_known_function(program, mode, chunk_id, arg_count);
            Ok(None)
        } else if arg_count < arity {
            if arg_count == 0 {
                let chunk = u32::try_from(chunk_id).unwrap_or_else(|_| {
                    solveig_base::ice!("chunk id {chunk_id} does not fit in u32")
                });
                let arity = u16::try_from(arity)
                    .unwrap_or_else(|_| solveig_base::ice!("arity {arity} does not fit in u16"));

                Ok(Some(Value::FunctionRef { chunk, arity }))
            } else {
                self.safe_point();
                let applied_args = self.pop_payload(arg_count)?;

                Ok(Some(self.alloc_heap(HeapObject::PartialApp {
                    chunk: chunk_id,
                    captures: PayloadStore::empty(),
                    applied_args,
                })))
            }
        } else {
            solveig_base::ice!(
                "over-application of known function chunk {chunk_id} (arity {arity}, got {arg_count})"
            );
        }
    }

    #[inline(always)]
    pub(super) fn take_callee_under_args(&mut self, arg_count: usize) -> Value {
        let callee_pos = self.stack.len() - arg_count - 1;
        let callee = self.stack_value_at(callee_pos);

        for i in callee_pos..self.stack.len() - 1 {
            let value = self.stack_value_at(i + 1);
            self.set_stack_value_at(i, value);
        }
        let Some(_removed_duplicate) = self.stack.pop() else {
            solveig_base::ice!("callee removal underflowed the VM stack");
        };

        callee
    }

    pub(super) fn call_builtin(
        &mut self,
        id: solveig_ast::ast::BuiltinId,
        arg_count: usize,
    ) -> Result<Value, RuntimeError> {
        let Some(builtin) = builtins::lookup(id) else {
            return Err(RuntimeError::builtin(format!(
                "unknown builtin id {}",
                id.0
            )));
        };

        if arg_count != builtin.arity {
            return Err(RuntimeError::builtin(format!(
                "builtin `{}` expected {} arguments, got {}",
                builtin.name, builtin.arity, arg_count
            )));
        }

        let Some(args_start) = self.stack.len().checked_sub(arg_count) else {
            solveig_base::ice!("builtin call stack underflow");
        };
        let args = self
            .stack
            .get(args_start..)
            .expect("ICE: builtin argument slice out of bounds")
            .to_vec();
        let mut ctx = VmCtx::new(self);
        let result = (builtin.run)(&mut ctx, &args)?;
        self.stack.truncate(args_start);

        Ok(result)
    }

    pub(super) fn call_value_for_result(
        &mut self,
        program: &BytecodeProgram,
        callee: Value,
        args: &[Value],
    ) -> Result<Value, StepOutcome> {
        for arg in args {
            self.push(*arg);
        }

        let checkpoint = self.temporary_roots.len();
        self.temporary_roots.push(callee);
        self.safe_point();
        let Some(callee) = self.temporary_roots.get(checkpoint).copied() else {
            solveig_base::ice!("rooted callback callee disappeared at a safe point");
        };
        self.temporary_roots.truncate(checkpoint);

        match self.invoke_value(program, InvokeMode::HaltCall, callee, args.len())? {
            Some(value) => Ok(value),
            None if self.reductions_left == 0 => Err(StepOutcome::Yielded),
            None => self.dispatch(program),
        }
    }

    pub(super) fn resume_after_return(&mut self, result: Value) -> Option<Value> {
        let frame_base = self.frame_base;
        self.stack.truncate(frame_base);

        let Some(continuation) = self.continuations.pop() else {
            solveig_base::ice!("return with empty continuation stack");
        };

        match continuation {
            Continuation::Halt => Some(result),

            Continuation::CallerFrame {
                chunk,
                pc,
                frame_base,
            } => {
                self.chunk = chunk;
                self.pc = pc;
                self.frame_base = frame_base;
                self.push(result);
                None
            }

            Continuation::PublishGlobalThenHalt { global_index } => {
                self.publish_global(global_index, result);
                Some(result)
            }

            Continuation::PublishGlobalThenResume {
                global_index,
                chunk,
                pc,
                frame_base,
            } => {
                self.publish_global(global_index, result);
                self.chunk = chunk;
                self.pc = pc;
                self.frame_base = frame_base;
                self.push(result);
                None
            }

            Continuation::IoBind(_)
            | Continuation::IoCatch(_)
            | Continuation::IoCatchDefect(_)
            | Continuation::IoFinally(_)
            | Continuation::IoRestore(_)
            | Continuation::IoRestoreDefect(_)
            | Continuation::IoRestoreMask(_)
            | Continuation::IoRestoreInterruption { .. }
            | Continuation::IoRestoreExit { .. } => {
                solveig_base::ice!("IO continuation reached bytecode return handling")
            }
        }
    }

    /// The sole mutable publication site in the I4 write-barrier inventory.
    /// Both global stores are scanned as roots on every minor collection, so
    /// publication needs no remembered-set insertion while remaining visible.
    fn publish_global(&mut self, global_index: usize, result: Value) {
        let Some(global_slot) = self.globals.get_mut(global_index) else {
            solveig_base::ice!("global publish index {global_index} out of bounds");
        };
        let waiters = match global_slot {
            GlobalSlot::Evaluating { owner, waiters } if *owner == self.process.id => {
                std::mem::take(waiters)
            }
            GlobalSlot::Evaluating { .. }
            | GlobalSlot::Thunk { .. }
            | GlobalSlot::Evaluated(_)
            | GlobalSlot::Failed(_) => {
                solveig_base::ice!("global result published by a process that does not own it")
            }
        };
        *global_slot = GlobalSlot::Evaluated(result);
        let Some(cached_value) = self.evaluated_globals.get_mut(global_index) else {
            solveig_base::ice!("global value cache index {global_index} out of bounds");
        };
        *cached_value = result;

        let global_index = GlobalIndex(global_index);
        for waiter_id in waiters {
            let waiter = self.inactive_processes.require_mut(waiter_id);
            if waiter.status != ProcStatus::Blocked(BlockReason::Blackhole(global_index)) {
                solveig_base::ice!("global blackhole waiter has a mismatched process status");
            }
            waiter.stack.push(result);
            waiter.status = ProcStatus::Runnable;
            self.run_queue.push_back(waiter_id);
        }
    }
}

fn chunk_function_shape(program: &BytecodeProgram, chunk_id: usize) -> (usize, usize) {
    match program.chunk(chunk_id).kind {
        ChunkKind::Function {
            capture_count,
            arity,
        } => (capture_count as usize, arity as usize),
        ChunkKind::GlobalThunk => solveig_base::ice!("thunk has no arity"),
    }
}

pub(super) fn chunk_arity(program: &BytecodeProgram, chunk_id: usize) -> usize {
    let (_, arity) = chunk_function_shape(program, chunk_id);
    arity
}
