# HARDEN-001 checkpoint

## Last safe state

The safety audit is complete; implementation has not started.

## Established evidence

- Public bytecode structures are mutable and directly constructible.
- Public `Machine::exec_compiled*` methods do not verify their input.
- Eight unchecked execution sites rely on emitter/type-checker assumptions.
- The raw instruction fetch optimization had no compelling measured gain in
  the recorded performance work.

## Exact next action

Inspect current bytecode construction, snapshot, and execution APIs; write the
verification invariants before changing representation visibility.

## Do not redo

- Scoped process, HTTP, time, randomness, networking, or formatter design.
- The repository-wide safety audit.
