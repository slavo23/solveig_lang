# Phase I — VM core: continuation discipline, processes, generational GC

Requires M and H. This phase replaces the execution core so that green threads,
exceptions, cancellation, the REPL's interrupt, and eventually a debugger are
all consequences of one mechanism rather than four features.

Tasks I1–I6 are behavior-preserving: golden run output byte-identical.

Required reading: THEORY.md §Runtime, §GC. Key references: Marlow & Peyton
Jones, "Making a fast curry" (the eval/apply model the VM already uses); the
AOSA chapter on GHC's runtime (safe points at allocation, why context switches
are cheap when they only happen there); Appel, "Simple generational garbage
collection and fast allocation"; Jones, Hosking & Moss, *The Garbage Collection
Handbook*, ch. 2–5 and 9.

## Expected architecture (read with ARCHITECTURE.md)

All of this lives in `solveig-vm`, whose one-sentence responsibility is
"bytecode, the interpreter, the heap and collector, processes, the scheduler,
builtins". Nothing here may reach into resolve, check or the driver.

Module layout after this phase:

```
solveig-vm/src/
  bytecode/            instruction set, emission from closure IR, dump
  heap/                object layout, nursery, old generation, forwarding
  gc.rs                Roots enumeration + minor/major collection
  process.rs           Process: stacks, continuations, io stack, status
  runtime.rs           Runtime: program, globals, heap, queues, process table
  scheduler.rs         run queue, step loop, spawn, deadlock detection
  interpret/           the dispatch loop and call/return handling
  builtins/            registry + native implementations
  io.rs                the IO machine (trampolined) and the offload interface
```

Type hierarchy and ownership, stated explicitly because it is easy to blur:

- `Runtime` **owns** the heap, globals, constructor caches, the process table,
  the run queue, the timer queue and the IO completion queue. It is the only
  thing that outlives a single step.
- `Process` **owns** its value stack, continuation stack, IO stack, pc, frame
  base, status and reduction budget. It owns no heap memory — only `Value`s,
  which are indices.
- `Roots` **borrows** from `Runtime` and every `Process`. It is the single
  enumeration used by the collector *and* by the debug post-collection heap
  walk. Adding VM state that holds `Value`s without updating `Roots` is a
  correctness bug, and with a copying collector it is a *stale pointer* bug, not
  merely a leak.
- The interpreter is a free function `run(&mut Runtime, &mut Process) ->
  StepOutcome`, not a method on a god object. That signature is what keeps the
  scheduler and the interpreter separable.

Dependency direction inside the crate: `bytecode` and `heap` know nothing about
`Process`; `Process` knows nothing about the scheduler; the scheduler knows
nothing about specific builtins. If you need an upward reference, the state is
in the wrong struct.

## Design principles for the whole phase

- **One continuation stack inside the VM. The interpreter never recurses into
  itself from Rust.** Every suspension point is the same operation: push a
  frame, return to the loop. M3 removed the unbounded recursion from IO; this
  phase removes the remaining bounded re-entry (`call_value_for_result`).
- **The root set is explicit, complete and precise.** Nothing that must survive
  an allocation lives only in a Rust local. A copying collector makes this
  non-negotiable: unrooted values are not merely leaked, they are stale
  pointers after objects move.
- **Forward-compatibility with parallelism** (PARALLELISM_NOTE.md): no VM state
  in statics; `Value`/`ObjId` are meaningful only alongside their own heap;
  `Runtime` owns everything shared.
- **No user-visible change.** Delimited continuations are a runtime capability,
  not a language feature (decision 22).

---

## I1 Continuation discipline

- Audit every place the interpreter re-enters itself from Rust
  (`call_value_for_result` and its callers, builtins that apply closures, the
  IO machine's continuation application, `Show`-based display).
- Replace each with a continuation frame: the caller pushes a frame describing
  what to do with the result and returns to the dispatch loop, which resumes it.
- After this task, the interpreter is a single loop over `(pc, stacks)` with no
  Rust-stack depth proportional to program behavior.
- Acceptance: a deeply nested chain through builtins and IO runs in constant
  native stack; goldens byte-identical.

## I2 Split `Runtime` from `Process`

- `Process` (per green thread): `id`, `chunk`, `pc`, `frame_base`,
  `stack: Vec<Value>`, `continuations`, `io_stack`, `current_io`, `status`,
  `reductions_left`.
- `Runtime` (shared): `program`, `globals`, `heap`, constructor caches,
  run queue, process table, IO subsystem.
- `ProcStatus`: `Runnable | Running | Blocked(BlockReason) | Finished(Value) |
  Failed(RuntimeError)`.
- The interpreter becomes `fn run(rt: &mut Runtime, proc: &mut Process) ->
  StepOutcome` with `StepOutcome = Yielded | Blocked | Finished(_) | Failed(_)`,
  mirroring GHC's enumeration of reasons a thread returns to the scheduler.
- `Roots` now enumerates every process's stacks plus runtime-level roots.
- Structural only; goldens byte-identical.

## I3 Object layout for a copying collector

Design the layout **before** implementing the nursery, so it is done once.

- Every heap object needs: a kind tag, a size derivable without external
  tables, and space for a forwarding pointer during collection (overwriting the
  header of a moved object is the standard trick).
- `ObjId` remains an index, not a raw pointer (CODE_GUIDE §4 — no data in ID
  bits). Decide and document how ids behave across a copying collection:
  recommended is that `ObjId` denotes a slot in the *current* space and the
  collector rewrites every root and every traced field, so ids are stable only
  within a collection cycle.
- Payload stores (`PayloadStore`, `ByteStore`) must be copied or compacted
  alongside objects; decide whether payloads move with their owner or live in
  a separate space with their own forwarding.
- Write the design into `docs/vm.md` before coding it, and have it reviewed
  against the GC Handbook chapters cited above.

## I4 Generational GC: nursery and minor collections

- **Nursery**: a fixed-size region, bump-allocated. Allocation on the fast path
  is "increment pointer, compare against limit". The limit check doubles as the
  safe point (GHC's trick: force the check to fail by zeroing the limit when
  the scheduler wants to preempt).
- **Minor collection**: copy survivors from the nursery into the old
  generation; cost is proportional to survivors, not heap size. Functional
  programs typically survive a few percent, so minor collections should be
  microseconds.
- **Old generation**: reuse the existing mark-sweep for major collections
  initially. Compaction can come later with benchmark justification.
- **Write barriers**: needed only where an old object can come to reference a
  young one. In Solveig that is a short list — channel state (Phase J), global
  slot forcing, and any future mutable primitive. Enumerate the list explicitly
  in `docs/vm.md`; a barrier missing from that list is a correctness bug, and
  the list must be updated by any task adding mutation.
- **Testing**: `SOLVEIG_GC_STRESS=1` (collect at every allocation) must pass
  the whole suite. Add the post-collection heap-walk assertion from M2. Add
  allocation-heavy goldens that force many minor collections and at least one
  major.
- Acceptance: full suite green under stress mode; goldens byte-identical;
  allocation benchmark from Phase O's baseline improves (record numbers even
  though O is later).

## I5 Preemption and safe points

- Reduction counter on `Process`, decremented at calls, backward jumps and
  allocations. On exhaustion the interpreter returns `Yielded` with consistent
  state.
- Safe points are exactly the allocation-limit check plus call/backward-jump.
  **One definition, used by preemption, GC, interruption and (later) the
  debugger** — do not grow a second notion of "safe point".
- `SOLVEIG_REDUCTIONS=<n>` configurable; default chosen and documented.
- **Deterministic mode** `SOLVEIG_SCHED_DETERMINISTIC=1`: fixed budget, strict
  FIFO run queue. Tests default to it (invariant I9).

## I6 Scheduler and `spawn`

- Single OS thread. Run queue plus process table in `Runtime`.
- Loop: pop a runnable process, run to a `StepOutcome`, then re-queue, park, or
  retire.
- `spawn : IO () -> IO ThreadId` as a builtin.
- **Main-thread semantics** (decided): when the main thread finishes, the
  program exits and other threads are killed. A failed non-main thread reports
  to stderr and does not kill the program; a failed main thread terminates with
  that error. Document both; add goldens.
- Tests: two spawned threads interleave with an asserted exact order under
  deterministic mode; a spinning pure thread does not starve another; nested
  spawn; 10,000 threads complete. Single-threaded goldens byte-identical.

## I7 Blocking IO off the scheduler thread

- A small OS-thread pool. A process issues a request, becomes
  `Blocked(Io(request_id))`, and the scheduler continues. A completion queue is
  drained each iteration and wakes the waiting process.
- **Results are converted to heap values on the scheduler thread**: workers
  return plain Rust data (`String`, `Vec<u8>`, `io::Error`) and the scheduler
  allocates. The heap is not thread-safe and must not become so.
- Empty run queue with blocked processes → wait on the completion queue rather
  than spin. Empty run queue with nothing blocked → deadlock; terminate with a
  clear error, as GHC does.
- Tests: two threads reading from supplied stdin interleave; a program blocked
  forever reports deadlock instead of hanging; IO goldens unchanged.

## I8 Debugger forward-compatibility

Not building a debugger (owner: "might be needed, not a priority"), only
preserving the ability to.

- Keep a bytecode-offset → source-span table, always on (measure later; do not
  optimize it away now).
- Keep frame boundaries introspectable in `Process` — do not collapse or elide
  frames as an optimization without recording that it forecloses stepping.
- Ensure a process can be stopped at a safe point and its frame stack walked.
- Write a short `docs/debugging-hooks.md` stating what exists and what a future
  DAP implementation would need. No DAP code.

## I9 Documentation

- `docs/vm.md`: value representation, object layout and forwarding, the
  eval/apply convention, the continuation machine, the root set, the write
  barrier list, generational design, process/runtime split, scheduler loop and
  safe points, and the invariants a contributor must not break. This is a
  deliverable; later phases are written against it.

## Exit criteria

- Interpreter is one loop; no Rust-stack recursion proportional to program
  behavior.
- `Runtime`/`Process` split; `StepOutcome`.
- Generational GC with bump-allocated nursery; whole suite green under
  `SOLVEIG_GC_STRESS=1`; write-barrier list documented.
- Preemption, deterministic mode, `spawn`, blocking-IO offload, deadlock
  detection all working.
- Debugger hooks preserved and documented.
- Golden run output byte-identical throughout.
- `docs/vm.md` written.
