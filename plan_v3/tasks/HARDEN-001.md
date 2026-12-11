# HARDEN-001 — Verified bytecode execution boundary

## Outcome

Invalid bytecode cannot trigger Rust undefined behavior. Every public execution
path accepts only verified bytecode or performs verification before dispatch.

## Evidence

`BytecodeProgram` and instruction data are publicly constructible, while VM
dispatch uses unchecked stack, local, instruction-pointer, type, and global
cache operations under emitter-only assumptions.

## Scope

- Audit every bytecode construction and execution path.
- Define the smallest complete verified representation or validation boundary.
- Remove unchecked operations without demonstrated material value.
- Validate indices, control flow, stack effects, slots, arities, captures, and
  metadata needed by remaining execution assumptions.
- Add malformed-bytecode and internal-emitter regression tests.

## Non-goals

- No bytecode serialization format, register VM, JIT, or unrelated optimizer.
- Do not redesign public Solveig language semantics.

## Acceptance criteria

- [x] Safe Rust callers cannot construct data that reaches unchecked execution
      without verification.
- [x] User source and malformed embedding input produce controlled errors or
      compiler-internal errors, never undefined behavior.
- [x] Every remaining `unsafe` operation has a locally proven invariant and a
      testable boundary.
- [x] Release-mode malformed-bytecode tests cover all verifier categories.
- [x] Existing programs and bytecode snapshots remain correct.
- [x] The `vm-runtime` profile passes.
