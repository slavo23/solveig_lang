//! Bounded malformed and structure-aware bytecode generation.
//! Both campaigns stop at the public verifier boundary; verified execution is
//! covered separately by the source-to-VM pipeline target.

use num_bigint::BigInt;
use solveig_ast::ast::{
    BinOp, BuiltinId, CtorId, CtorRuntimeInfo, CtorRuntimeRole, Literal, PRIM_TYS, StrLitId, UnOp,
};
use solveig_lower::LowerPattern;
use solveig_vm::bytecode::{
    BytecodeProgram, Chunk, ChunkKind, CompiledGlobal, Instr, MatchArm, MatchTable,
};

const MAX_CHUNKS: u8 = 4;
const MAX_CODE: u8 = 32;
const MAX_MATCH_TABLES: u8 = 4;
const MAX_MATCH_ARMS: u8 = 4;
const STRUCTURED_CASE_COUNT: u8 = 16;

/// Exercises the verifier with bounded, freely malformed metadata and code.
pub fn exercise_malformed(input: &[u8]) {
    let _ = malformed_program(input).verify();
}

/// Exercises valid bytecode shapes and one controlled structural corruption.
pub fn exercise_structured(input: &[u8]) {
    let _ = structured_program(input).verify();
}

fn malformed_program(input: &[u8]) -> BytecodeProgram {
    let mut bytes = Input::new(input);
    let chunk_count = 1 + bytes.byte() % MAX_CHUNKS;
    let chunks = (0..chunk_count)
        .map(|id| malformed_chunk(usize::from(id), &mut bytes))
        .collect();

    let global_count = bytes.byte() % 5;
    let globals = (0..global_count)
        .map(|index| CompiledGlobal {
            name: format!("global{}", bytes.byte() % (index.saturating_add(1))),
            chunk: usize::from(bytes.byte()),
        })
        .collect();

    let mut constructor_arities = bool_constructors();
    match bytes.byte() % 4 {
        0 => {}
        1 => {
            constructor_arities.pop();
        }
        2 => constructor_arities.push(constructor_arities[0].clone()),
        _ => constructor_arities.push(constructor(CtorId(bytes.u32()), "Fuzz", bytes.u16(), 1)),
    }

    let string_constants = (0..bytes.byte() % 4)
        .map(|_| format!("constant-{}", bytes.byte()))
        .collect();
    let big_int_constants = (0..bytes.byte() % 4)
        .map(|_| BigInt::from(bytes.i64()))
        .collect();
    let string_literals = (0..bytes.byte() % 4)
        .map(|_| format!("literal-{}", bytes.byte()))
        .collect();

    BytecodeProgram {
        chunks,
        globals,
        constructor_arities,
        string_constants,
        big_int_constants,
        string_literals,
    }
}

fn malformed_chunk(index: usize, bytes: &mut Input<'_>) -> Chunk {
    let id = if bytes.byte().is_multiple_of(3) {
        index
    } else {
        usize::from(bytes.byte())
    };
    let kind = if bytes.byte().is_multiple_of(2) {
        ChunkKind::GlobalThunk
    } else {
        ChunkKind::Function {
            capture_count: bytes.u16(),
            arity: bytes.u16(),
        }
    };
    let slot_count = bytes.u16();
    let code = (0..1 + bytes.byte() % MAX_CODE)
        .map(|_| instruction(bytes))
        .collect::<Vec<_>>();
    let span_count = match bytes.byte() % 3 {
        0 => code.len(),
        1 => code.len().saturating_sub(1),
        _ => code.len().saturating_add(1),
    };
    let match_tables = (0..bytes.byte() % MAX_MATCH_TABLES)
        .map(|_| match_table(bytes))
        .collect();

    Chunk {
        id,
        name: format!("chunk{index}"),
        kind,
        slot_count,
        code,
        source_spans: vec![None; span_count],
        match_tables,
    }
}

fn instruction(bytes: &mut Input<'_>) -> Instr {
    match bytes.byte() % 31 {
        0 => Instr::PushUnit,
        1 => Instr::PushInt(bytes.i64()),
        2 => Instr::PushBigInt(bytes.u32()),
        3 => Instr::PushFloat(f64::from_bits(bytes.u64())),
        4 => Instr::PushChar(char::from_u32(bytes.u32()).unwrap_or('\0')),
        5 => Instr::PushStr(bytes.u32()),
        6 => Instr::LoadLocal(bytes.u16()),
        7 => Instr::LoadGlobal(bytes.u32()),
        8 => Instr::LoadGlobalCached(bytes.u32()),
        9 => Instr::PushCtorFn {
            tag: bytes.u16(),
            arity: bytes.u16(),
        },
        10 => Instr::MakeClosure {
            chunk: bytes.u32(),
            capture_count: bytes.u16(),
        },
        11 => Instr::PushFunctionRef {
            chunk: bytes.u32(),
            arity: bytes.u16(),
        },
        12 => Instr::Unary(UnOp::Neg),
        13 => Instr::Binary(bin_op(bytes.byte())),
        14 => Instr::BinaryLocalInt {
            op: bin_op(bytes.byte()),
            local: bytes.u16(),
            rhs: bytes.i64(),
        },
        15 => Instr::BinaryLocals {
            op: bin_op(bytes.byte()),
            lhs: bytes.u16(),
            rhs: bytes.u16(),
        },
        16 => Instr::CallBuiltin {
            id: BuiltinId(bytes.u16()),
            arg_count: bytes.u16(),
        },
        17 => Instr::Pack {
            tag: bytes.u16(),
            arity: bytes.u16(),
            field_count: bytes.u16(),
        },
        18 => Instr::StoreLocal(bytes.u16()),
        19 => Instr::CallN {
            arg_count: bytes.u16(),
        },
        20 => Instr::CallKnown {
            chunk: bytes.u32(),
            arg_count: bytes.u16(),
        },
        21 => Instr::CallKnownLocal {
            chunk: bytes.u32(),
            arg_count: bytes.u16(),
            local: bytes.u16(),
        },
        22 => Instr::CallKnownLocals {
            chunk: bytes.u32(),
            arg_count: bytes.u16(),
            first: bytes.u16(),
            second: bytes.u16(),
        },
        23 => Instr::TailCallN {
            arg_count: bytes.u16(),
        },
        24 => Instr::TailCallKnown {
            chunk: bytes.u32(),
            arg_count: bytes.u16(),
        },
        25 => Instr::Return,
        26 => Instr::Jump(bytes.u32()),
        27 => Instr::JumpIfFalse(bytes.u32()),
        28 => Instr::Match(bytes.u16()),
        29 => Instr::Trap(bytes.u16()),
        _ => Instr::PushInt(bytes.i64()),
    }
}

fn bin_op(byte: u8) -> BinOp {
    match byte % 10 {
        0 => BinOp::Plus,
        1 => BinOp::Minus,
        2 => BinOp::Mult,
        3 => BinOp::Div,
        4 => BinOp::Mod,
        5 => BinOp::Less,
        6 => BinOp::Greater,
        7 => BinOp::LessOrEqual,
        8 => BinOp::GreaterOrEqual,
        _ => BinOp::Equal,
    }
}

fn match_table(bytes: &mut Input<'_>) -> MatchTable {
    let arms = (0..bytes.byte() % MAX_MATCH_ARMS)
        .map(|_| MatchArm {
            pattern: pattern(bytes),
            bind_slots: (0..bytes.byte() % 5)
                .map(|_| bytes.u16())
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            target: bytes.u32(),
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();

    MatchTable {
        arms,
        else_target: bytes.u32(),
    }
}

fn pattern(bytes: &mut Input<'_>) -> LowerPattern {
    let mut pattern = match bytes.byte() % 5 {
        0 => LowerPattern::Var,
        1 => LowerPattern::Wild,
        2 => LowerPattern::Lit(Literal::Int(bytes.i64())),
        3 => LowerPattern::Lit(Literal::BigInt(bytes.i64().to_string())),
        _ => LowerPattern::Lit(Literal::Str(StrLitId(bytes.u32()))),
    };
    let depth = usize::from(bytes.u16() % 300);
    for _ in 0..depth {
        pattern = LowerPattern::Con(bytes.u16(), vec![pattern]);
    }
    pattern
}

fn structured_program(input: &[u8]) -> BytecodeProgram {
    let mut bytes = Input::new(input);
    let case = bytes.byte() % STRUCTURED_CASE_COUNT;
    let mut program = valid_program(bytes.i64(), bytes.i64(), bin_op(bytes.byte()));

    match case {
        0 => {}
        1 => program.globals.push(program.globals[0].clone()),
        2 => program.chunks[0].id = 1,
        3 => set_code(&mut program, vec![Instr::PushStr(0), Instr::Return]),
        4 => set_code(&mut program, vec![Instr::LoadGlobal(1), Instr::Return]),
        5 => {
            program.constructor_arities.pop();
        }
        6 => set_code(
            &mut program,
            vec![Instr::PushFunctionRef { chunk: 9, arity: 0 }, Instr::Return],
        ),
        7 => set_code(&mut program, vec![Instr::LoadLocal(0), Instr::Return]),
        8 => set_code(
            &mut program,
            vec![
                Instr::CallBuiltin {
                    id: BuiltinId(u16::MAX),
                    arg_count: 0,
                },
                Instr::Return,
            ],
        ),
        9 => set_code(&mut program, vec![Instr::PushUnit, Instr::Match(0)]),
        10 => set_code(&mut program, vec![Instr::Jump(1)]),
        11 => set_code(&mut program, vec![Instr::Return]),
        12 => install_match(&mut program, LowerPattern::Wild, Box::new([])),
        13 => {
            program
                .constructor_arities
                .push(constructor(CtorId(100), "Node", 2, 1));
            let mut pattern = LowerPattern::Wild;
            for _ in 0..257 {
                pattern = LowerPattern::Con(2, vec![pattern]);
            }
            install_match(&mut program, pattern, Box::new([]));
        }
        14 => install_match(&mut program, LowerPattern::Var, Box::new([])),
        _ => install_function_call(&mut program),
    }
    program
}

fn valid_program(lhs: i64, rhs: i64, op: BinOp) -> BytecodeProgram {
    let code = vec![
        Instr::PushInt(lhs),
        Instr::PushInt(rhs),
        Instr::Binary(op),
        Instr::Return,
    ];
    BytecodeProgram {
        chunks: vec![Chunk {
            id: 0,
            name: "main".to_string(),
            kind: ChunkKind::GlobalThunk,
            slot_count: 0,
            source_spans: vec![None; code.len()],
            code,
            match_tables: Vec::new(),
        }],
        globals: vec![CompiledGlobal {
            name: "main".to_string(),
            chunk: 0,
        }],
        constructor_arities: bool_constructors(),
        string_constants: Vec::new(),
        big_int_constants: Vec::new(),
        string_literals: Vec::new(),
    }
}

fn bool_constructors() -> Vec<CtorRuntimeInfo> {
    vec![
        constructor(PRIM_TYS.true_ctor, "True", 0, 0),
        constructor(PRIM_TYS.false_ctor, "False", 1, 0),
    ]
}

fn constructor(ctor: CtorId, name: &str, tag: u16, arity: u16) -> CtorRuntimeInfo {
    CtorRuntimeInfo {
        ctor,
        role: CtorRuntimeRole::Ordinary,
        name: name.to_string(),
        short_name: name.to_string(),
        tag,
        arity,
    }
}

fn set_code(program: &mut BytecodeProgram, code: Vec<Instr>) {
    program.chunks[0].source_spans = vec![None; code.len()];
    program.chunks[0].code = code;
}

fn install_match(program: &mut BytecodeProgram, pattern: LowerPattern, bind_slots: Box<[u16]>) {
    program.chunks[0].match_tables = vec![MatchTable {
        arms: Box::new([MatchArm {
            pattern,
            bind_slots,
            target: 2,
        }]),
        else_target: 2,
    }];
    set_code(
        program,
        vec![
            Instr::PushUnit,
            Instr::Match(0),
            Instr::PushInt(1),
            Instr::Return,
        ],
    );
}

fn install_function_call(program: &mut BytecodeProgram) {
    program.chunks.push(Chunk {
        id: 1,
        name: "identity".to_string(),
        kind: ChunkKind::Function {
            capture_count: 0,
            arity: 1,
        },
        slot_count: 1,
        code: vec![Instr::LoadLocal(0), Instr::Return],
        source_spans: vec![None, None],
        match_tables: Vec::new(),
    });
    set_code(
        program,
        vec![
            Instr::PushInt(1),
            Instr::CallKnown {
                chunk: 1,
                arg_count: 1,
            },
            Instr::Return,
        ],
    );
}

struct Input<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Input<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn byte(&mut self) -> u8 {
        let byte = self.bytes.get(self.offset).copied().unwrap_or_default();
        self.offset = self.offset.saturating_add(1);
        byte
    }

    fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }

    fn u32(&mut self) -> u32 {
        u32::from_le_bytes([self.byte(), self.byte(), self.byte(), self.byte()])
    }

    fn u64(&mut self) -> u64 {
        u64::from_le_bytes([
            self.byte(),
            self.byte(),
            self.byte(),
            self.byte(),
            self.byte(),
            self.byte(),
            self.byte(),
            self.byte(),
        ])
    }

    fn i64(&mut self) -> i64 {
        i64::from_le_bytes(self.u64().to_le_bytes())
    }
}

#[cfg(test)]
mod tests {
    use solveig_vm::bytecode::BytecodeErrorKind;

    use super::*;

    #[test]
    fn malformed_corpus_reaches_metadata_code_matches_and_deep_patterns() {
        for seed in [
            &include_bytes!("../corpus/bytecode_verifier_malformed/emptyish")[..],
            &include_bytes!("../corpus/bytecode_verifier_malformed/deep-pattern")[..],
            &[][..],
            &[0; 64],
            &[u8::MAX; 256],
            b"malformed bytecode with deterministic structure",
        ] {
            exercise_malformed(seed);
        }
    }

    #[test]
    fn structured_cases_cover_every_verifier_error_category() {
        for seed in [
            &include_bytes!("../corpus/bytecode_verifier_structured/valid-arithmetic")[..],
            &include_bytes!("../corpus/bytecode_verifier_structured/match-depth")[..],
        ] {
            exercise_structured(seed);
        }

        let mut categories = Vec::new();
        for case in 0..STRUCTURED_CASE_COUNT {
            let program = structured_program(&[case]);
            match case {
                0 | 12 | 15 => {
                    program
                        .verify()
                        .expect("structured fixture should be valid");
                }
                _ => {
                    let error = program
                        .verify()
                        .expect_err("structured corruption should be rejected");
                    if !categories.contains(&error.kind()) {
                        categories.push(error.kind());
                    }
                }
            }
        }

        let expected = [
            BytecodeErrorKind::ProgramMetadata,
            BytecodeErrorKind::ChunkMetadata,
            BytecodeErrorKind::ConstantIndex,
            BytecodeErrorKind::GlobalIndex,
            BytecodeErrorKind::ConstructorMetadata,
            BytecodeErrorKind::ChunkReference,
            BytecodeErrorKind::LocalSlot,
            BytecodeErrorKind::Builtin,
            BytecodeErrorKind::MatchMetadata,
            BytecodeErrorKind::ControlFlow,
            BytecodeErrorKind::StackEffect,
        ];
        assert_eq!(categories.len(), expected.len());
        assert!(expected.into_iter().all(|kind| categories.contains(&kind)));
    }
}
