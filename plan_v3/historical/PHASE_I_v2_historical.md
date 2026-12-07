# Phase I — VM core restructure: trampolined IO, GC safety, processes, scheduler

Requires Phase G. This phase changes no observable behavior for existing
programs (goldens byte-identical) while replacing the execution core so that
concurrency, cancellation and blocking IO become possible.

Required reading: `SOLVEIG_REVIEW_2.md` §4; THEORY.md §Runtime.
Key references: Marlow, Peyton Jones, Singh, "Runtime Support for Multicore
Haskell" (ICFP 2009) for the capability/scheduler design; Marlow & Peyton
Jones, "Making a fast curry" (already the VM's eval/apply model); the AOSA
chapter on GHC (`https://aosabook.org/en/v2/ghc.html`) for safe points and why
allocation sites are the natural ones; the GHC `rts/Schedule.c` comment block
enumerating the reasons a thread returns to the scheduler (out of heap, timer
expiry, blocked, finished, stack overflow) — Solveig mirrors that list.

## Forward-compatibility rules (Phase K depends on these)

Every task in this phase must obey these, even though this phase is
single-OS-threaded:

- **No `Vm`-wide mutable state reachable from a running process except through
  the process itself or through explicitly shared runtime structures.** Process
  state and runtime state are separate types from I3 onward.
- **No `&mut` alias assumptions across a safe point.** Any code that resumes
  after a yield must re-read state rather than hold references across it.
- **Allocation is the safe point.** Do not introduce allocation paths that
  bypass the allocator entry point; Phase K makes that entry point the
  per-capability nursery check.
- **The root set is explicit and enumerable.** Never hold a `Value` in a Rust
  local across a call that can allocate unless it is also reachable from a
  root. This is invariant I8.

---

## I1 GC root-set audit and stress mode

**Context**: `crates/solveig-vm/src/vm.rs::collect_garbage` (roots = value
stack, `binding_buffer`, globals, nullary-ctor cache, bool cache) and
`perform_io` (holds `continuation` and `next` in Rust locals across calls that
allocate).

Do this task **first**, before restructuring, so the restructure has a test
that proves it fixed something.

- Add `SOLVEIG_GC_STRESS=1` (env var or `--gc-stress` flag): collect on every
  allocation. Also allow `SOLVEIG_GC_THRESHOLD=<n>` to lower the threshold.
- Write the failing test: an IO program performing ~200k binds where each step
  allocates (read a line from supplied stdin, append a string, print), run
  under stress mode. Expect it to fail today with an ICE, a wrong result, or
  a crash. **Record the observed failure in DECISIONS.md** — if it does *not*
  fail, say so explicitly; the analysis in the review may be wrong and the
  owner needs to know.
- Add a `Roots` abstraction: one place that enumerates all roots, used both by
  the collector and by a debug-mode assertion that walks the heap and verifies
  no reachable object is unmarked after a collection.
- Document the root set in a `//!` header on the GC module. Any future
  addition of VM state that holds `Value`s must update it (add this to the
  module docs as an explicit instruction).

## I2 Trampolined IO machine

**Context**: `vm.rs::perform_io`, `IoAction` in `heap.rs`.

`perform_io` recurses in Rust for `Bind`, so native stack grows per IO step
(hard ceiling around tens of thousands of steps, hit by any `repl`-style loop
such as `examples/scry`) and intermediate values are unrooted.

- Replace with an explicit machine held **inside the VM/process state** (so it
  is a GC root):
  ```
  current: Value                 // the action being performed
  io_stack: Vec<IoFrame>         // continuations awaiting a result
  enum IoFrame { Bind(Value) }   // the continuation function
  ```
- Loop: inspect `current`; for `Pure(v)` pop a frame and apply the
  continuation to `v` (which yields a new action → `current`); for
  `Bind(a, k)` push `IoFrame::Bind(k)` and set `current = a`; for a primitive
  action perform the effect and treat the result as `Pure`. Terminate when
  `current` is `Pure` and `io_stack` is empty.
- Applying a continuation calls back into the bytecode interpreter. Keep that
  a *bounded* re-entry (the interpreter runs until it returns a value), and
  make sure the value it returns is rooted before the next allocation.
- Add `io_stack` and `current` to the root set (I1).
- Acceptance: the I1 stress test passes; a new golden case runs an IO loop of
  1,000,000 steps in constant native stack (measure with a small stack via
  `std::thread::Builder::new().stack_size(...)` in the test to make regression
  detection sharp); all IO goldens byte-identical.

## I3 Split `Runtime` from `Process`

**Context**: `struct Vm` currently owns registers, stacks, heap, globals and
caches together.

- `Process` (per green thread): `id: ThreadId`, `chunk`, `pc`, `frame_base`,
  `stack: Vec<Value>`, `continuations: Vec<Continuation>`, `io_stack`,
  `current_io`, `status: ProcStatus`, `reductions_left: u32`.
- `Runtime` (shared): `program: BytecodeProgram`, `globals`, `heap`,
  `nullary_ctors`, `bools`, `run_queue`, `next_thread_id`, IO subsystem.
- `ProcStatus`: `Runnable | Running | Blocked(BlockReason) | Finished(Value) |
  Failed(RuntimeError)`.
- The interpreter becomes `fn run(rt: &mut Runtime, proc: &mut Process) ->
  StepOutcome`, where `StepOutcome` is `Yielded | Blocked | Finished(Value) |
  Failed(err)` — mirroring GHC's `StgThreadReturnCode`.
- Root set now = all processes' stacks + io stacks + globals + caches. Update
  `Roots` accordingly.
- Purely structural; no behavior change. Goldens byte-identical.

## I4 Preemption: reductions and safe points

- Add a reduction counter to `Process`, decremented on: every function call,
  every backward jump, and every allocation. On reaching zero, the interpreter
  returns `Yielded` at that safe point with all state consistent.
- Default budget: pick a value (GHC's context switch is timer-based at ~20 ms;
  BEAM uses 2000 reductions) and make it configurable via
  `SOLVEIG_REDUCTIONS=<n>`. Document the choice.
- **Deterministic mode**: `SOLVEIG_SCHED_DETERMINISTIC=1` fixes the budget and
  the run-queue discipline (strict FIFO) so concurrency tests are reproducible
  (invariant I9). Tests default to deterministic mode.
- Acceptance: a pure infinite loop (`loop x = loop x`) in one thread does not
  prevent another runnable thread from making progress — testable only after
  I5, so land the counter here and the test with I5.

## I5 Scheduler and `spawn`

- Single OS thread. `Runtime` owns a run queue (`VecDeque<ProcessId>`) and a
  process table (`Slab<Process>` or `Vec<Option<Process>>` with a free list —
  match the heap's existing style).
- Scheduler loop: pop a runnable process, run it until `StepOutcome`, then
  re-queue (`Yielded`), park (`Blocked`), or retire (`Finished`/`Failed`).
- `spawn : IO () -> IO ThreadId` as a builtin: allocates a process whose
  initial IO action is the given action, enqueues it, returns its id.
- Main-thread semantics (**decide and document**): the recommended rule is
  GHC's — when the main thread finishes, the program exits and other threads
  are killed. Record it in DECISIONS.md; add a golden case demonstrating it.
- A `Failed` non-main thread: default is to print the error to stderr and
  continue (GHC prints uncaught exceptions from `forkIO` threads). A `Failed`
  main thread terminates the program with that error. Document both.
- Tests: two spawned threads interleave under deterministic mode with an
  asserted exact output order; a spinning pure thread does not starve another
  (I4's test); spawn inside spawn; 10,000 spawned threads complete.
- Goldens: existing single-threaded programs must be byte-identical (a single
  main process on the run queue).

## I6 Blocking IO off the scheduler thread

- Blocking primitives (`readLine`, `readFile`, `writeFile`, and everything
  Phase L adds) must not block the scheduler.
- Mechanism: a small OS-thread pool. The process issues a request, transitions
  to `Blocked(BlockReason::Io(request_id))`, and the scheduler continues. A
  completion queue (`std::sync::mpsc` or a mutex-protected queue) delivers
  results; the scheduler drains it each iteration and wakes the waiting
  process with the result value.
- The result must be turned into heap values **on the scheduler thread**
  (the heap is not yet thread-safe): the worker returns plain Rust data
  (`String`, `Vec<u8>`, `io::Error`), and the scheduler allocates.
- If the run queue is empty and processes are blocked, the scheduler waits on
  the completion queue rather than spinning. If the run queue is empty and
  nothing is blocked, that is deadlock: terminate with a clear error
  ("all threads are blocked forever") — GHC does exactly this.
- Tests: two threads each reading from supplied stdin sources interleave; a
  program that blocks forever reports the deadlock error rather than hanging;
  IO goldens unchanged.

## I7 Runtime errors become first-class values

Preparation for Phase J's exceptions, done here because it touches the same
code.

- `RuntimeError` gains structure: a variant enum (`DivideByZero`,
  `PatternMatchFail { span }`, `IoFailure { … }`, `CyclicGlobal { name }`,
  `HeapExhausted`, `UserError { message }`) rather than a message string.
- Errors carry the failing thread id and, where available, a source span
  (bytecode chunks should record the span of the definition being executed —
  add a chunk→span table if it is cheap; if not, log to Backlog and proceed
  with definition names only).
- The CLI renders runtime errors through the same `Diagnostic` machinery where
  a span exists, so runtime failures look like compile failures.
- Tests: golden run cases for division by zero and a cyclic global, asserting
  the rendered message.

## I8 Documentation

- `docs/vm.md`: value representation, heap layout, the eval/apply calling
  convention, the IO machine, the root set, process/runtime split, scheduler
  loop and safe points, and the invariants a contributor must not break.
  This document is a deliverable, not a nicety — Phase K will be written
  against it.

## Exit criteria

- IO loops run in constant native stack; the GC stress test passes.
- `Runtime`/`Process` split complete; interpreter returns a `StepOutcome`.
- Preemption works; a spinning thread cannot starve others.
- `spawn` works; deterministic scheduler mode exists and tests use it.
- Blocking IO is offloaded; deadlock is detected and reported.
- Structured `RuntimeError`.
- Golden run output byte-identical throughout the phase.
- `docs/vm.md` written.
