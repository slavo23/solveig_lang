//! Operand-stack dataflow for structurally valid bytecode chunks.

use super::{BytecodeError, BytecodeErrorKind};
use crate::bytecode::{Chunk, Instr, MatchTable};
use std::collections::VecDeque;

// Following Kildall (1973) and JVM Spec §4.10.2: propagate an exact operand
// depth through the CFG and require every control-flow join to agree.
pub(super) fn verify_stack(chunk: &Chunk, chunk_id: usize) -> Result<(), BytecodeError> {
    let mut depths = vec![None; chunk.code.len()];
    let mut pending = VecDeque::from([(0usize, 0usize)]);
    while let Some((pc, depth)) = pending.pop_front() {
        let Some(slot) = depths.get_mut(pc) else {
            return Err(error(
                BytecodeErrorKind::ControlFlow,
                chunk_id,
                pc,
                "control flow escaped the chunk",
            ));
        };
        if let Some(expected) = *slot {
            if expected != depth {
                return Err(error(
                    BytecodeErrorKind::StackEffect,
                    chunk_id,
                    pc,
                    format!("control-flow join has operand depths {expected} and {depth}"),
                ));
            }
            continue;
        }
        *slot = Some(depth);
        let Some(instr) = chunk.code.get(pc).copied() else {
            return Err(error(
                BytecodeErrorKind::ControlFlow,
                chunk_id,
                pc,
                "control flow escaped the chunk",
            ));
        };
        let pop = |count: usize| {
            depth.checked_sub(count).ok_or_else(|| {
                error(
                    BytecodeErrorKind::StackEffect,
                    chunk_id,
                    pc,
                    format!("needs {count} operands but only {depth} are available"),
                )
            })
        };
        let push = |base: usize| {
            base.checked_add(1).ok_or_else(|| {
                error(
                    BytecodeErrorKind::StackEffect,
                    chunk_id,
                    pc,
                    "operand depth overflow",
                )
            })
        };
        let fallthrough = |next_depth: usize, pending: &mut VecDeque<_>| {
            let next = pc + 1;
            if next >= chunk.code.len() {
                return Err(error(
                    BytecodeErrorKind::ControlFlow,
                    chunk_id,
                    pc,
                    "execution falls past the end of the chunk",
                ));
            }
            pending.push_back((next, next_depth));
            Ok(())
        };

        match instr {
            Instr::PushUnit
            | Instr::PushInt(_)
            | Instr::PushBigInt(_)
            | Instr::PushFloat(_)
            | Instr::PushChar(_)
            | Instr::PushStr(_)
            | Instr::LoadLocal(_)
            | Instr::LoadGlobal(_)
            | Instr::LoadGlobalCached(_)
            | Instr::PushCtorFn { .. }
            | Instr::PushFunctionRef { .. }
            | Instr::BinaryLocalInt { .. }
            | Instr::BinaryLocals { .. } => fallthrough(push(depth)?, &mut pending)?,
            Instr::MakeClosure { capture_count, .. } => {
                fallthrough(push(pop(capture_count as usize)?)?, &mut pending)?;
            }
            Instr::Unary(_) => fallthrough(push(pop(1)?)?, &mut pending)?,
            Instr::Binary(_) => fallthrough(push(pop(2)?)?, &mut pending)?,
            Instr::CallBuiltin { arg_count, .. } | Instr::CallKnown { arg_count, .. } => {
                fallthrough(push(pop(arg_count as usize)?)?, &mut pending)?;
            }
            Instr::CallKnownLocal { arg_count, .. } => {
                fallthrough(push(pop(arg_count as usize - 1)?)?, &mut pending)?;
            }
            Instr::CallKnownLocals { arg_count, .. } => {
                fallthrough(push(pop(arg_count as usize - 2)?)?, &mut pending)?;
            }
            Instr::Pack { field_count, .. } => {
                fallthrough(push(pop(field_count as usize)?)?, &mut pending)?;
            }
            Instr::StoreLocal(_) => fallthrough(pop(1)?, &mut pending)?,
            Instr::CallN { arg_count } => {
                fallthrough(push(pop(arg_count as usize + 1)?)?, &mut pending)?;
            }
            Instr::TailCallN { arg_count } => {
                let _ = pop(arg_count as usize + 1)?;
            }
            Instr::TailCallKnown { arg_count, .. } => {
                let _ = pop(arg_count as usize)?;
            }
            Instr::Return => {
                if depth != 1 {
                    return Err(error(
                        BytecodeErrorKind::StackEffect,
                        chunk_id,
                        pc,
                        format!("return requires one operand, found {depth}"),
                    ));
                }
            }
            Instr::Jump(target) => pending.push_back((target as usize, depth)),
            Instr::JumpIfFalse(target) => {
                let depth = pop(1)?;
                pending.push_back((target as usize, depth));
                fallthrough(depth, &mut pending)?;
            }
            Instr::Match(table_index) => {
                let depth = pop(1)?;
                let Some(MatchTable { arms, else_target }) =
                    chunk.match_tables.get(table_index as usize)
                else {
                    return Err(error(
                        BytecodeErrorKind::MatchMetadata,
                        chunk_id,
                        pc,
                        "match table disappeared during stack verification",
                    ));
                };
                pending.push_back((*else_target as usize, depth));
                pending.extend(arms.iter().map(|arm| (arm.target as usize, depth)));
            }
            Instr::Trap(_) => {}
        }
    }
    Ok(())
}

fn error(
    kind: BytecodeErrorKind,
    chunk: usize,
    pc: usize,
    message: impl Into<String>,
) -> BytecodeError {
    BytecodeError::at_instruction(kind, chunk, pc, message)
}
