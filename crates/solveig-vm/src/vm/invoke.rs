//! Dynamic function, closure, partial-application, and constructor invocation.
//! Value-shape failures are reported because erased bytecode cannot prove them.

use super::call::chunk_arity;
use super::*;
use crate::bytecode::BytecodeProgram;
use crate::heap::{BoundPrefix, HeapObject, PayloadRef, PayloadStore};
use crate::values::{ObjId, Value};

impl Interpreter<'_> {
    pub(super) fn invoke_value(
        &mut self,
        program: &BytecodeProgram,
        mode: InvokeMode,
        callee: Value,
        arg_count: usize,
    ) -> Result<Option<Value>, RuntimeError> {
        match callee {
            Value::CtorFn { tag, arity } => self
                .apply_constructor(None, tag, arity, PayloadStore::empty(), arg_count)
                .map(Some),
            Value::FunctionRef { chunk, arity } => {
                let chunk_id = chunk as usize;
                let arity = arity as usize;
                if arg_count == arity {
                    self.enter_known_function(program, mode, chunk_id, arg_count);
                    Ok(None)
                } else if arg_count < arity {
                    self.safe_point();
                    let applied_args = self.pop_payload(arg_count)?;
                    Ok(Some(self.alloc_heap(HeapObject::PartialApp {
                        chunk: chunk_id,
                        captures: PayloadStore::empty(),
                        applied_args,
                    })))
                } else {
                    Err(RuntimeError::invalid_bytecode_value(format!(
                        "function of arity {arity} received {arg_count} arguments"
                    )))
                }
            }
            Value::Obj(id) => {
                let checkpoint = self.temporary_roots.len();
                self.temporary_roots.push(Value::Obj(id));
                self.safe_point();
                let Some(rooted_callee) = self.temporary_roots.get(checkpoint).copied() else {
                    solveig_base::ice!("rooted heap callee disappeared");
                };
                let Value::Obj(id) = rooted_callee else {
                    solveig_base::ice!("heap callee root changed value kind during collection");
                };
                let result = self.invoke_heap_object(program, mode, id, arg_count);
                self.temporary_roots.truncate(checkpoint);
                result
            }
            value => Err(RuntimeError::invalid_bytecode_value(format!(
                "attempted to call non-callable value {value:?}"
            ))),
        }
    }

    fn invoke_heap_object(
        &mut self,
        program: &BytecodeProgram,
        mode: InvokeMode,
        id: ObjId,
        arg_count: usize,
    ) -> Result<Option<Value>, RuntimeError> {
        match self.heap.get(id) {
            HeapObject::Closure { chunk, captures } => {
                let chunk = *chunk;
                let captures = *captures;
                let arity = chunk_arity(program, chunk);
                if arg_count == arity {
                    self.enter_function(
                        program,
                        mode,
                        chunk,
                        BoundPrefix {
                            owner: Some(id),
                            captures,
                            applied_args: PayloadStore::empty(),
                        },
                        arg_count,
                    );
                    Ok(None)
                } else if arg_count < arity {
                    self.ensure_single_managed_payload(captures.len().saturating_add(arg_count))?;
                    let applied_args = self.pop_payload(arg_count)?;
                    let captures = self.heap.clone_payload(id, captures);
                    Ok(Some(self.alloc_heap(HeapObject::PartialApp {
                        chunk,
                        captures,
                        applied_args,
                    })))
                } else {
                    Err(RuntimeError::invalid_bytecode_value(format!(
                        "closure of arity {arity} received {arg_count} arguments"
                    )))
                }
            }
            HeapObject::PartialApp {
                chunk,
                captures,
                applied_args,
            } => {
                let chunk = *chunk;
                let captures = *captures;
                let applied_args = *applied_args;
                let arity = chunk_arity(program, chunk);
                let total = applied_args.len().checked_add(arg_count).ok_or_else(|| {
                    RuntimeError::invalid_bytecode_value(
                        "partial-function argument count overflowed usize",
                    )
                })?;
                if total == arity {
                    self.enter_function(
                        program,
                        mode,
                        chunk,
                        BoundPrefix {
                            owner: Some(id),
                            captures,
                            applied_args,
                        },
                        arg_count,
                    );
                    Ok(None)
                } else if total < arity {
                    self.ensure_single_managed_payload(captures.len().saturating_add(total))?;
                    let captures = self.heap.clone_payload(id, captures);
                    let applied_args = self.heap.alloc_concat_payload_and_stack_tail(
                        Some(id),
                        applied_args,
                        &mut self.process.stack,
                        arg_count,
                    );
                    Ok(Some(self.alloc_heap(HeapObject::PartialApp {
                        chunk,
                        captures,
                        applied_args,
                    })))
                } else {
                    Err(RuntimeError::invalid_bytecode_value(format!(
                        "partial function of arity {arity} received {total} total arguments"
                    )))
                }
            }
            HeapObject::PartialCtor {
                tag,
                arity,
                applied_args,
            } => self
                .apply_constructor(Some(id), *tag, *arity, *applied_args, arg_count)
                .map(Some),
            HeapObject::Data0 { tag }
            | HeapObject::Data1 { tag, .. }
            | HeapObject::Data2 { tag, .. }
            | HeapObject::DataN { tag, .. } => Err(RuntimeError::invalid_bytecode_value(format!(
                "attempted to call saturated constructor tag {tag}"
            ))),
            HeapObject::Str { .. }
            | HeapObject::Bytes { .. }
            | HeapObject::BigInt { .. }
            | HeapObject::IoAction(_)
            | HeapObject::Chan(_) => Err(RuntimeError::invalid_bytecode_value(
                "attempted to call a non-callable heap value",
            )),
            HeapObject::Forwarded(_) => {
                solveig_base::ice!("forwarding entry reached callable-object invocation");
            }
        }
    }

    fn apply_constructor(
        &mut self,
        owner: Option<ObjId>,
        tag: u16,
        arity: u16,
        existing: PayloadRef,
        n_new: usize,
    ) -> Result<Value, RuntimeError> {
        self.safe_point();
        let Some(total) = existing.len().checked_add(n_new) else {
            return Err(RuntimeError::invalid_bytecode_value(
                "constructor application argument count overflowed",
            ));
        };
        if total == arity as usize {
            if existing.is_empty() {
                return Ok(match n_new {
                    0 => self.alloc_heap(HeapObject::Data0 { tag }),
                    1 => {
                        let field = self.pop();
                        self.alloc_heap(HeapObject::Data1 { tag, field })
                    }
                    2 => {
                        let field1 = self.pop();
                        let field0 = self.pop();
                        self.alloc_heap(HeapObject::Data2 {
                            tag,
                            field0,
                            field1,
                        })
                    }
                    _ => {
                        let fields = self.pop_payload(n_new)?;
                        self.alloc_heap(HeapObject::DataN { tag, fields })
                    }
                });
            }
            self.ensure_single_managed_payload(total)?;
            let fields = self.heap.alloc_concat_payload_and_stack_tail(
                owner,
                existing,
                &mut self.process.stack,
                n_new,
            );
            Ok(self.alloc_heap(HeapObject::DataN { tag, fields }))
        } else if total < arity as usize {
            self.ensure_single_managed_payload(total)?;
            let applied_args = self.heap.alloc_concat_payload_and_stack_tail(
                owner,
                existing,
                &mut self.process.stack,
                n_new,
            );
            Ok(self.alloc_heap(HeapObject::PartialCtor {
                tag,
                arity,
                applied_args,
            }))
        } else {
            Err(RuntimeError::invalid_bytecode_value(format!(
                "constructor tag {tag} of arity {arity} received {total} arguments"
            )))
        }
    }
}
