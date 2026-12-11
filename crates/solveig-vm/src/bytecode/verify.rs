//! Structural bytecode verification at the public execution boundary.
//! The verifier proves every index and stack-shape invariant needed by dispatch.

use super::{BytecodeProgram, Chunk, ChunkKind, Instr};
use crate::builtins;
use num_bigint::BigInt;
use solveig_ast::ast::{Literal, PRIM_TYS};
use solveig_lower::LowerPattern;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

mod stack;

use stack::verify_stack;

const MAX_PATTERN_DEPTH: usize = 256;

/// Classifies a malformed bytecode program without exposing verifier internals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BytecodeErrorKind {
    ProgramMetadata,
    ChunkMetadata,
    ConstantIndex,
    GlobalIndex,
    ConstructorMetadata,
    ChunkReference,
    LocalSlot,
    Builtin,
    MatchMetadata,
    ControlFlow,
    StackEffect,
}

/// Describes one structural bytecode verification failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeError {
    kind: BytecodeErrorKind,
    chunk: Option<usize>,
    instruction: Option<usize>,
    message: String,
}

impl BytecodeError {
    /// Returns the stable category of this verification failure.
    pub fn kind(&self) -> BytecodeErrorKind {
        self.kind
    }

    /// Returns the affected chunk when the failure is chunk-local.
    pub fn chunk(&self) -> Option<usize> {
        self.chunk
    }

    /// Returns the affected instruction offset when one exists.
    pub fn instruction(&self) -> Option<usize> {
        self.instruction
    }

    fn program(kind: BytecodeErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            chunk: None,
            instruction: None,
            message: message.into(),
        }
    }

    fn for_chunk(kind: BytecodeErrorKind, chunk: usize, message: impl Into<String>) -> Self {
        Self {
            kind,
            chunk: Some(chunk),
            instruction: None,
            message: message.into(),
        }
    }

    fn at_instruction(
        kind: BytecodeErrorKind,
        chunk: usize,
        instruction: usize,
        message: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            chunk: Some(chunk),
            instruction: Some(instruction),
            message: message.into(),
        }
    }
}

impl fmt::Display for BytecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid bytecode")?;
        if let Some(chunk) = self.chunk {
            write!(f, " in chunk {chunk}")?;
        }
        if let Some(instruction) = self.instruction {
            write!(f, " at instruction {instruction}")?;
        }
        write!(f, ": {}", self.message)
    }
}

impl std::error::Error for BytecodeError {}

pub(crate) struct VerifiedBytecodeProgram(BytecodeProgram);

impl VerifiedBytecodeProgram {
    pub(crate) fn as_program(&self) -> &BytecodeProgram {
        &self.0
    }

    pub(crate) fn into_program(self) -> BytecodeProgram {
        self.0
    }
}

impl std::ops::Deref for VerifiedBytecodeProgram {
    type Target = BytecodeProgram;

    fn deref(&self) -> &Self::Target {
        self.as_program()
    }
}

impl BytecodeProgram {
    /// Verifies that dispatch can execute this program without structural failures.
    pub fn verify(&self) -> Result<(), BytecodeError> {
        verify_program(self)
    }

    pub(crate) fn into_verified(self) -> Result<VerifiedBytecodeProgram, BytecodeError> {
        self.verify()?;
        Ok(VerifiedBytecodeProgram(self))
    }
}

fn verify_program(program: &BytecodeProgram) -> Result<(), BytecodeError> {
    let constructors = verify_constructors(program)?;
    verify_chunks(program, &constructors)?;
    verify_globals(program)?;
    Ok(())
}

fn verify_constructors(program: &BytecodeProgram) -> Result<BTreeMap<u16, u16>, BytecodeError> {
    let mut constructors = BTreeMap::new();
    let mut identities = BTreeSet::new();
    for info in &program.constructor_arities {
        if !identities.insert(info.ctor) {
            return Err(BytecodeError::program(
                BytecodeErrorKind::ConstructorMetadata,
                format!("constructor {:?} has duplicate metadata", info.ctor),
            ));
        }
        if constructors.insert(info.tag, info.arity).is_some() {
            return Err(BytecodeError::program(
                BytecodeErrorKind::ConstructorMetadata,
                format!("constructor tag {} is duplicated", info.tag),
            ));
        }
    }

    for (name, ctor) in [("True", PRIM_TYS.true_ctor), ("False", PRIM_TYS.false_ctor)] {
        if !program
            .constructor_arities
            .iter()
            .any(|info| info.ctor == ctor && info.arity == 0)
        {
            return Err(BytecodeError::program(
                BytecodeErrorKind::ConstructorMetadata,
                format!("runtime metadata is missing nullary `{name}`"),
            ));
        }
    }
    Ok(constructors)
}

fn verify_chunks(
    program: &BytecodeProgram,
    constructors: &BTreeMap<u16, u16>,
) -> Result<(), BytecodeError> {
    for (chunk_id, chunk) in program.chunks.iter().enumerate() {
        if chunk.id != chunk_id {
            return Err(BytecodeError::for_chunk(
                BytecodeErrorKind::ChunkMetadata,
                chunk_id,
                format!("declares id {} instead of {chunk_id}", chunk.id),
            ));
        }
        if chunk.code.is_empty() {
            return Err(BytecodeError::for_chunk(
                BytecodeErrorKind::ChunkMetadata,
                chunk_id,
                "contains no instructions",
            ));
        }
        if chunk.source_spans.len() != chunk.code.len() {
            return Err(BytecodeError::for_chunk(
                BytecodeErrorKind::ChunkMetadata,
                chunk_id,
                "source span count does not match instruction count",
            ));
        }
        if let ChunkKind::Function {
            capture_count,
            arity,
        } = chunk.kind
            && capture_count
                .checked_add(arity)
                .is_none_or(|initial| initial > chunk.slot_count)
        {
            return Err(BytecodeError::for_chunk(
                BytecodeErrorKind::ChunkMetadata,
                chunk_id,
                "function captures and arguments exceed its local slots",
            ));
        }

        for (pc, instr) in chunk.code.iter().enumerate() {
            verify_instruction(program, constructors, chunk, chunk_id, pc, *instr)?;
        }
        verify_stack(chunk, chunk_id)?;
    }
    Ok(())
}

fn verify_globals(program: &BytecodeProgram) -> Result<(), BytecodeError> {
    let mut names = BTreeSet::new();
    let mut chunks = BTreeSet::new();
    for global in &program.globals {
        if !names.insert(global.name.as_str()) {
            return Err(BytecodeError::program(
                BytecodeErrorKind::ProgramMetadata,
                format!("global name `{}` is duplicated", global.name),
            ));
        }
        let Some(chunk) = program.chunks.get(global.chunk) else {
            return Err(BytecodeError::program(
                BytecodeErrorKind::ChunkReference,
                format!(
                    "global `{}` references missing chunk {}",
                    global.name, global.chunk
                ),
            ));
        };
        if !matches!(chunk.kind, ChunkKind::GlobalThunk) {
            return Err(BytecodeError::program(
                BytecodeErrorKind::ChunkReference,
                format!("global `{}` references a function chunk", global.name),
            ));
        }
        if !chunks.insert(global.chunk) {
            return Err(BytecodeError::program(
                BytecodeErrorKind::ProgramMetadata,
                format!("global chunk {} is assigned more than once", global.chunk),
            ));
        }
    }
    Ok(())
}

fn verify_instruction(
    program: &BytecodeProgram,
    constructors: &BTreeMap<u16, u16>,
    chunk: &Chunk,
    chunk_id: usize,
    pc: usize,
    instr: Instr,
) -> Result<(), BytecodeError> {
    let fail = |kind, message| BytecodeError::at_instruction(kind, chunk_id, pc, message);
    let local = |slot: u16| {
        (slot < chunk.slot_count).then_some(()).ok_or_else(|| {
            fail(
                BytecodeErrorKind::LocalSlot,
                format!("local slot {slot} exceeds slot count {}", chunk.slot_count),
            )
        })
    };
    let target = |target: u32| {
        ((target as usize) < chunk.code.len())
            .then_some(())
            .ok_or_else(|| {
                fail(
                    BytecodeErrorKind::ControlFlow,
                    format!("target {target} is outside the chunk"),
                )
            })
    };

    match instr {
        Instr::PushBigInt(index) if program.big_int_constants.get(index as usize).is_none() => {
            Err(fail(
                BytecodeErrorKind::ConstantIndex,
                format!("BigInt constant {index} is missing"),
            ))
        }
        Instr::PushStr(index) if program.string_constants.get(index as usize).is_none() => {
            Err(fail(
                BytecodeErrorKind::ConstantIndex,
                format!("string constant {index} is missing"),
            ))
        }
        Instr::LoadLocal(slot)
        | Instr::StoreLocal(slot)
        | Instr::BinaryLocalInt { local: slot, .. } => local(slot),
        Instr::BinaryLocals { lhs, rhs, .. } => local(lhs).and_then(|()| local(rhs)),
        Instr::LoadGlobal(index) | Instr::LoadGlobalCached(index) => program
            .globals
            .get(index as usize)
            .map(|_| ())
            .ok_or_else(|| {
                fail(
                    BytecodeErrorKind::GlobalIndex,
                    format!("global {index} is missing"),
                )
            }),
        Instr::PushCtorFn { tag, arity } => verify_constructor(constructors, tag, arity, &fail),
        Instr::Pack {
            tag,
            arity,
            field_count,
        } => {
            verify_constructor(constructors, tag, arity, &fail)?;
            if field_count != arity {
                return Err(fail(
                    BytecodeErrorKind::ConstructorMetadata,
                    format!("constructor tag {tag} packs {field_count} of {arity} fields"),
                ));
            }
            Ok(())
        }
        Instr::MakeClosure {
            chunk: target_chunk,
            capture_count,
        } => verify_function(program, target_chunk, Some(capture_count), None, &fail),
        Instr::PushFunctionRef {
            chunk: target_chunk,
            arity,
        } => verify_function(program, target_chunk, Some(0), Some(arity), &fail),
        Instr::CallKnown {
            chunk: target_chunk,
            arg_count,
        }
        | Instr::TailCallKnown {
            chunk: target_chunk,
            arg_count,
        } => verify_known_call(program, target_chunk, arg_count, &fail),
        Instr::CallKnownLocal {
            chunk: target_chunk,
            arg_count,
            local: slot,
        } => {
            local(slot)?;
            if arg_count == 0 {
                return Err(fail(
                    BytecodeErrorKind::ChunkReference,
                    "local known call has no argument".to_string(),
                ));
            }
            verify_known_call(program, target_chunk, arg_count, &fail)
        }
        Instr::CallKnownLocals {
            chunk: target_chunk,
            arg_count,
            first,
            second,
        } => {
            local(first)?;
            local(second)?;
            if arg_count < 2 {
                return Err(fail(
                    BytecodeErrorKind::ChunkReference,
                    "two-local known call has fewer than two arguments".to_string(),
                ));
            }
            verify_known_call(program, target_chunk, arg_count, &fail)
        }
        Instr::CallBuiltin { id, arg_count } => {
            let Some(builtin) = builtins::lookup(id) else {
                return Err(fail(
                    BytecodeErrorKind::Builtin,
                    format!("builtin {} is unknown", id.0),
                ));
            };
            if builtin.arity != arg_count as usize {
                return Err(fail(
                    BytecodeErrorKind::Builtin,
                    format!(
                        "builtin `{}` expects {} arguments, not {arg_count}",
                        builtin.name, builtin.arity
                    ),
                ));
            }
            Ok(())
        }
        Instr::Jump(jump) | Instr::JumpIfFalse(jump) => target(jump),
        Instr::Match(table) => {
            verify_match_table(program, constructors, chunk, chunk_id, pc, table)
        }
        Instr::PushUnit
        | Instr::PushInt(_)
        | Instr::PushFloat(_)
        | Instr::PushChar(_)
        | Instr::Unary(_)
        | Instr::Binary(_)
        | Instr::CallN { .. }
        | Instr::TailCallN { .. }
        | Instr::Return
        | Instr::Trap(_)
        | Instr::PushBigInt(_)
        | Instr::PushStr(_) => Ok(()),
    }
}

fn verify_constructor(
    constructors: &BTreeMap<u16, u16>,
    tag: u16,
    arity: u16,
    fail: &impl Fn(BytecodeErrorKind, String) -> BytecodeError,
) -> Result<(), BytecodeError> {
    match constructors.get(&tag) {
        Some(expected) if *expected == arity => Ok(()),
        Some(expected) => Err(fail(
            BytecodeErrorKind::ConstructorMetadata,
            format!("constructor tag {tag} has arity {expected}, not {arity}"),
        )),
        None => Err(fail(
            BytecodeErrorKind::ConstructorMetadata,
            format!("constructor tag {tag} is missing"),
        )),
    }
}

fn verify_function(
    program: &BytecodeProgram,
    chunk: u32,
    captures: Option<u16>,
    arity: Option<u16>,
    fail: &impl Fn(BytecodeErrorKind, String) -> BytecodeError,
) -> Result<(), BytecodeError> {
    let Some(target) = program.chunks.get(chunk as usize) else {
        return Err(fail(
            BytecodeErrorKind::ChunkReference,
            format!("function chunk {chunk} is missing"),
        ));
    };
    let ChunkKind::Function {
        capture_count,
        arity: target_arity,
    } = target.kind
    else {
        return Err(fail(
            BytecodeErrorKind::ChunkReference,
            format!("chunk {chunk} is not a function"),
        ));
    };
    if captures.is_some_and(|expected| expected != capture_count) {
        return Err(fail(
            BytecodeErrorKind::ChunkReference,
            format!("function chunk {chunk} expects {capture_count} captures"),
        ));
    }
    if arity.is_some_and(|expected| expected != target_arity) {
        return Err(fail(
            BytecodeErrorKind::ChunkReference,
            format!("function chunk {chunk} has arity {target_arity}"),
        ));
    }
    Ok(())
}

fn verify_known_call(
    program: &BytecodeProgram,
    chunk: u32,
    arg_count: u16,
    fail: &impl Fn(BytecodeErrorKind, String) -> BytecodeError,
) -> Result<(), BytecodeError> {
    verify_function(program, chunk, Some(0), None, fail)?;
    let Some(target) = program.chunks.get(chunk as usize) else {
        return Err(fail(
            BytecodeErrorKind::ChunkReference,
            format!("function chunk {chunk} is missing"),
        ));
    };
    let ChunkKind::Function { arity, .. } = target.kind else {
        return Err(fail(
            BytecodeErrorKind::ChunkReference,
            "known call target is not a function".to_string(),
        ));
    };
    if arg_count > arity {
        return Err(fail(
            BytecodeErrorKind::ChunkReference,
            format!("known call passes {arg_count} arguments to arity {arity}"),
        ));
    }
    Ok(())
}

fn verify_match_table(
    program: &BytecodeProgram,
    constructors: &BTreeMap<u16, u16>,
    chunk: &Chunk,
    chunk_id: usize,
    pc: usize,
    table_index: u16,
) -> Result<(), BytecodeError> {
    let fail = |message| {
        BytecodeError::at_instruction(BytecodeErrorKind::MatchMetadata, chunk_id, pc, message)
    };
    let Some(table) = chunk.match_tables.get(table_index as usize) else {
        return Err(fail(format!("match table {table_index} is missing")));
    };
    verify_match_target(chunk, table.else_target, &fail)?;
    for arm in &table.arms {
        verify_match_target(chunk, arm.target, &fail)?;
        let binders = verify_pattern(program, constructors, &arm.pattern, &fail)?;
        if binders != arm.bind_slots.len() {
            return Err(fail(format!(
                "pattern binds {binders} values but records {} slots",
                arm.bind_slots.len()
            )));
        }
        for &slot in &arm.bind_slots {
            if slot >= chunk.slot_count {
                return Err(fail(format!(
                    "pattern local slot {slot} exceeds slot count {}",
                    chunk.slot_count
                )));
            }
        }
    }
    Ok(())
}

fn verify_match_target(
    chunk: &Chunk,
    target: u32,
    fail: &impl Fn(String) -> BytecodeError,
) -> Result<(), BytecodeError> {
    ((target as usize) < chunk.code.len())
        .then_some(())
        .ok_or_else(|| fail(format!("match target {target} is outside the chunk")))
}

fn verify_pattern(
    program: &BytecodeProgram,
    constructors: &BTreeMap<u16, u16>,
    pattern: &LowerPattern,
    fail: &impl Fn(String) -> BytecodeError,
) -> Result<usize, BytecodeError> {
    let mut binders = 0usize;
    let mut pending = vec![(pattern, 1usize)];
    while let Some((pattern, depth)) = pending.pop() {
        if depth > MAX_PATTERN_DEPTH {
            return Err(fail(format!("pattern depth exceeds {MAX_PATTERN_DEPTH}")));
        }
        match pattern {
            LowerPattern::Var => binders += 1,
            LowerPattern::Wild
            | LowerPattern::Lit(Literal::Int(_))
            | LowerPattern::Lit(Literal::Float(_))
            | LowerPattern::Lit(Literal::Char(_)) => {}
            LowerPattern::Lit(Literal::BigInt(value)) => {
                if value.parse::<BigInt>().is_err() {
                    return Err(fail(
                        "pattern contains an invalid BigInt literal".to_string(),
                    ));
                }
            }
            LowerPattern::Lit(Literal::Str(id)) => {
                if program.string_literals.get(id.0 as usize).is_none() {
                    return Err(fail(format!("pattern string literal {} is missing", id.0)));
                }
            }
            LowerPattern::Con(tag, subs) => {
                let Some(arity) = constructors.get(tag) else {
                    return Err(fail(format!("pattern constructor tag {tag} is missing")));
                };
                if usize::from(*arity) != subs.len() {
                    return Err(fail(format!(
                        "pattern constructor tag {tag} expects {arity} fields, not {}",
                        subs.len()
                    )));
                }
                pending.extend(subs.iter().rev().map(|sub| (sub, depth + 1)));
            }
        }
    }
    Ok(binders)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::{ChunkKind, CompiledGlobal, MatchArm, MatchTable};
    use crate::vm::Machine;
    use solveig_ast::ast::{BuiltinId, CtorRuntimeInfo, CtorRuntimeRole, UnOp};

    #[test]
    fn valid_program_satisfies_the_execution_boundary() {
        valid_program().verify().expect("fixture should be valid");
    }

    #[test]
    fn malformed_programs_cover_every_verifier_category() {
        struct Case {
            expected: BytecodeErrorKind,
            corrupt: fn(&mut BytecodeProgram),
        }

        let cases = [
            Case {
                expected: BytecodeErrorKind::ProgramMetadata,
                corrupt: |program| program.globals.push(program.globals[0].clone()),
            },
            Case {
                expected: BytecodeErrorKind::ChunkMetadata,
                corrupt: |program| program.chunks[0].id = 1,
            },
            Case {
                expected: BytecodeErrorKind::ConstantIndex,
                corrupt: |program| set_code(program, vec![Instr::PushStr(0), Instr::Return]),
            },
            Case {
                expected: BytecodeErrorKind::GlobalIndex,
                corrupt: |program| set_code(program, vec![Instr::LoadGlobal(1), Instr::Return]),
            },
            Case {
                expected: BytecodeErrorKind::ConstructorMetadata,
                corrupt: |program| {
                    let _ = program.constructor_arities.pop();
                },
            },
            Case {
                expected: BytecodeErrorKind::ChunkReference,
                corrupt: |program| {
                    set_code(
                        program,
                        vec![Instr::PushFunctionRef { chunk: 9, arity: 0 }, Instr::Return],
                    );
                },
            },
            Case {
                expected: BytecodeErrorKind::LocalSlot,
                corrupt: |program| set_code(program, vec![Instr::LoadLocal(0), Instr::Return]),
            },
            Case {
                expected: BytecodeErrorKind::Builtin,
                corrupt: |program| {
                    set_code(
                        program,
                        vec![
                            Instr::CallBuiltin {
                                id: BuiltinId(u16::MAX),
                                arg_count: 0,
                            },
                            Instr::Return,
                        ],
                    );
                },
            },
            Case {
                expected: BytecodeErrorKind::MatchMetadata,
                corrupt: |program| {
                    set_code(program, vec![Instr::PushUnit, Instr::Match(0)]);
                },
            },
            Case {
                expected: BytecodeErrorKind::ControlFlow,
                corrupt: |program| set_code(program, vec![Instr::Jump(1)]),
            },
            Case {
                expected: BytecodeErrorKind::StackEffect,
                corrupt: |program| set_code(program, vec![Instr::Return]),
            },
        ];

        for case in cases {
            let mut program = valid_program();
            (case.corrupt)(&mut program);

            let error = program.verify().expect_err("corruption should be rejected");

            assert_eq!(error.kind(), case.expected, "{error}");
        }
    }

    #[test]
    fn function_references_validate_captures_and_arities() {
        let mut captured = valid_program();
        captured.chunks.push(function_chunk(1, 1, 2));
        set_code(
            &mut captured,
            vec![
                Instr::MakeClosure {
                    chunk: 1,
                    capture_count: 0,
                },
                Instr::Return,
            ],
        );

        let capture_error = captured
            .verify()
            .expect_err("capture mismatch should be rejected");

        assert_eq!(capture_error.kind(), BytecodeErrorKind::ChunkReference);

        let mut over_applied = valid_program();
        over_applied.chunks.push(function_chunk(1, 0, 1));
        set_code(
            &mut over_applied,
            vec![
                Instr::PushInt(1),
                Instr::PushInt(2),
                Instr::CallKnown {
                    chunk: 1,
                    arg_count: 2,
                },
                Instr::Return,
            ],
        );

        let arity_error = over_applied
            .verify()
            .expect_err("known-call over-application should be rejected");

        assert_eq!(arity_error.kind(), BytecodeErrorKind::ChunkReference);
    }

    #[test]
    fn match_metadata_validates_patterns_binders_and_slots() {
        let cases = [
            MatchArm {
                pattern: LowerPattern::Var,
                bind_slots: Box::new([]),
                target: 2,
            },
            MatchArm {
                pattern: LowerPattern::Con(0, vec![LowerPattern::Wild]),
                bind_slots: Box::new([]),
                target: 2,
            },
            MatchArm {
                pattern: LowerPattern::Var,
                bind_slots: Box::new([1]),
                target: 2,
            },
        ];

        for arm in cases {
            let mut program = valid_program();
            program.chunks[0].slot_count = 1;
            program.chunks[0].match_tables = vec![MatchTable {
                arms: Box::new([arm]),
                else_target: 2,
            }];
            set_code(
                &mut program,
                vec![
                    Instr::PushUnit,
                    Instr::Match(0),
                    Instr::PushInt(1),
                    Instr::Return,
                ],
            );

            let error = program
                .verify()
                .expect_err("malformed match metadata should be rejected");

            assert_eq!(error.kind(), BytecodeErrorKind::MatchMetadata);
        }
    }

    #[test]
    fn operand_stack_growth_across_a_loop_is_rejected() {
        let mut program = valid_program();
        set_code(&mut program, vec![Instr::PushUnit, Instr::Jump(0)]);

        let error = program
            .verify()
            .expect_err("loop stack depth should have one fixed point");

        assert_eq!(error.kind(), BytecodeErrorKind::StackEffect);
    }

    #[test]
    fn public_execution_rejects_structurally_invalid_bytecode() {
        let mut program = valid_program();
        set_code(&mut program, vec![Instr::Return]);

        let Err(error) = Machine::exec_compiled(&program, "main") else {
            panic!("invalid bytecode reached Runtime");
        };

        assert_eq!(error.code, 5);
        assert!(error.message.starts_with("invalid bytecode"));
    }

    #[test]
    fn erased_value_mismatches_are_controlled_runtime_errors() {
        let cases = [
            vec![Instr::PushChar('x'), Instr::Unary(UnOp::Neg), Instr::Return],
            vec![
                Instr::PushInt(1),
                Instr::CallN { arg_count: 0 },
                Instr::Return,
            ],
            vec![
                Instr::PushInt(1),
                Instr::JumpIfFalse(4),
                Instr::PushInt(2),
                Instr::Jump(5),
                Instr::PushInt(3),
                Instr::Return,
            ],
        ];

        for code in cases {
            let mut program = valid_program();
            set_code(&mut program, code);
            program
                .verify()
                .expect("fixture should be structurally valid");

            let Err(error) = Machine::exec_compiled(&program, "main") else {
                panic!("erased value mismatch executed successfully");
            };

            assert_eq!(error.code, 5);
            assert!(error.message.starts_with("invalid bytecode"));
        }
    }

    fn valid_program() -> BytecodeProgram {
        BytecodeProgram {
            chunks: vec![Chunk {
                id: 0,
                name: "main".to_string(),
                kind: ChunkKind::GlobalThunk,
                slot_count: 0,
                code: vec![Instr::PushInt(1), Instr::Return],
                source_spans: vec![None, None],
                match_tables: Vec::new(),
            }],
            globals: vec![CompiledGlobal {
                name: "main".to_string(),
                chunk: 0,
            }],
            constructor_arities: vec![
                bool_constructor(PRIM_TYS.true_ctor, "True", 0),
                bool_constructor(PRIM_TYS.false_ctor, "False", 1),
            ],
            string_constants: Vec::new(),
            big_int_constants: Vec::new(),
            string_literals: Vec::new(),
        }
    }

    fn bool_constructor(ctor: solveig_ast::ast::CtorId, name: &str, tag: u16) -> CtorRuntimeInfo {
        CtorRuntimeInfo {
            ctor,
            role: CtorRuntimeRole::Ordinary,
            name: name.to_string(),
            short_name: name.to_string(),
            tag,
            arity: 0,
        }
    }

    fn function_chunk(id: usize, capture_count: u16, arity: u16) -> Chunk {
        Chunk {
            id,
            name: format!("function{id}"),
            kind: ChunkKind::Function {
                capture_count,
                arity,
            },
            slot_count: capture_count + arity,
            code: vec![Instr::LoadLocal(0), Instr::Return],
            source_spans: vec![None, None],
            match_tables: Vec::new(),
        }
    }

    fn set_code(program: &mut BytecodeProgram, code: Vec<Instr>) {
        program.chunks[0].source_spans = vec![None; code.len()];
        program.chunks[0].code = code;
    }
}
