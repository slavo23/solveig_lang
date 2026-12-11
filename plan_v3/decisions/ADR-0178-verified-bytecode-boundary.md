# ADR-0178 — Verified bytecode execution boundary

Date: 2026-12-07  
Status: accepted  
Task: HARDEN-001

## Context

`BytecodeProgram`, its chunks, and instructions are public mutable Rust data so
the compiler, snapshots, and embedding tests can inspect and construct them.
The VM nevertheless treated that data as trusted compiler output. Dispatch
contained unchecked instruction, stack, local-slot, global-cache, and value-kind
accesses whose safety depended on emitter and type-checker assumptions that a
safe Rust caller could bypass.

Bytecode contains enough metadata to prove its structural execution invariants,
but it is type-erased: generic call, arithmetic, and conditional instructions
cannot statically prove the runtime kind of the values they consume.

## Decision

Keep `BytecodeProgram` as public inspectable data and add one VM-owned structural
verifier. It validates program/chunk metadata, pools and references, constructor
and call shapes, builtins, local slots, match metadata, control flow, and exact
operand-stack depth. A private `VerifiedBytecodeProgram` capability can be
constructed only after verification, and every private `Runtime` constructor
requires that capability. Every public `Machine::exec_compiled*` route verifies
before entry lookup or host subsystem startup.

Remove all `unsafe` and unchecked execution access from `solveig-vm`. Structural
invariants that become impossible after verification use checked internal-error
boundaries; value kinds that erased bytecode cannot prove are checked during
dispatch. Malformed structures and erased value-shape mismatches return stable
`RuntimeError` code 5. Release-mode tests mutate valid programs to cover every
verifier category as well as dynamic value-shape failures.

## Consequences

Raw bytecode remains useful for compiler snapshots and embedders, but it is no
longer an executable capability. Execution pays one linear verification pass;
the public compiled entry points already cloned their input, and no serialized
format or long-lived trusted cache is introduced. Compiler-produced bytecode
rejected by this boundary is a compiler bug, while hostile or accidentally
malformed embedding data cannot reach undefined behavior. Existing Solveig
language semantics and valid bytecode dumps remain unchanged.
