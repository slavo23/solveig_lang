# HARDEN-001 checkpoint

## Last safe state

The verified-bytecode execution boundary is complete. Public raw bytecode stays
inspectable and constructible, but every public execution path verifies it and
private runtime construction requires the internal verified capability. The VM
contains no `unsafe` operations or unchecked indexing.

## Implemented boundary

- `BytecodeProgram::verify` checks program and chunk metadata, constants,
  globals, constructors, chunks, captures, arities, builtins, local slots,
  match tables, binders, control flow, and exact operand-stack depth.
- `BytecodeErrorKind` provides stable malformed-input categories with optional
  chunk and instruction locations through `BytecodeError`.
- `VerifiedBytecodeProgram` is private to `solveig-vm`; every `Runtime`
  constructor requires it, while all `Machine::exec_compiled*` routes verify
  before entry lookup or host subsystem startup.
- Structurally impossible execution failures use checked internal-error
  boundaries. Erased arithmetic, callable, conditional, and application-shape
  mismatches return controlled `RuntimeError` code 5.
- Dynamic invocation is isolated in `vm/invoke.rs`; instruction, stack, local,
  and global-cache access no longer use unchecked Rust operations.
- Dumping a raw program with a missing match table renders the malformed entry
  rather than panicking.
- ADR #178, `docs/vm.md`, the type registry, and the theory registry record the
  boundary and its Kildall/JVM stack-dataflow basis.

## Validation evidence

- `cargo test -p solveig-vm`: 66 passed, 1 intentionally ignored.
- `cargo test --release -p solveig-vm bytecode::verify::tests`: all 7 malformed
  structure and erased-value cases passed in optimized code.
- `SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`: 66 passed, 1 intentionally
  ignored.
- `cargo xtask test all`: complete conformance, integration, formatter corpus,
  tutorials, HTTP/TLS, VM, crate, and documentation test corpus passed.
- `cargo fmt --all -- --check`, workspace all-target/all-feature Clippy with
  warnings denied, and `git diff --check` passed.
- Release testing exposed and fixed a pre-existing configuration error where a
  test-only GC liveness query was unavailable without debug assertions.
- No `.snap.new` files remain and no `unsafe`, `get_unchecked`,
  `unwrap_unchecked`, or `unreachable_unchecked` occurs under
  `crates/solveig-vm/src`.

## Exact next action

Run `cargo xtask agent verify` to record fingerprinted `vm-runtime` evidence,
then run `cargo xtask agent finish`. The workflow must complete HARDEN-001 and
activate HARDEN-002, compiler nesting protection, without manual state edits.

## Do not redo

- The verified-bytecode representation or verifier-category design.
- Scoped process, HTTP, time, randomness, networking, or formatter work.
- The repository-wide safety audit.
