# Phase I — VM core: one continuation stack, processes, generational GC

Requires Phase R. This phase replaces the execution core so that green threads,
exceptions, cancellation, REPL interruption and (later) a debugger are all
consequences of one mechanism.

Tasks I1–I6 are behaviour-preserving: golden run output byte-identical.

**Read first:** THEORY.md §Runtime and §GC; `docs/vm.md` if it exists yet
(I9 writes it). Every algorithmic task below names the reference to cite.

---

## Ground truth: what the VM looks like today

Verified against the code; do not assume anything beyond this.

```
crates/solveig-vm/src/
  lib.rs            15
  values.rs        150   Value, Continuation, IoFrame, GlobalSlot, caches
  heap.rs          518   Heap, HeapObject, IoAction, PayloadStore, ByteStore
  bytecode.rs      142   + bytecode/lower.rs 533, bytecode/dump.rs 255
  builtins.rs      645
  display.rs       128
  vm/mod.rs        261   struct Vm, InvokeMode, entry points
  vm/call.rs       617   call/return/apply
  vm/dispatch.rs   455   the interpreter loop
  vm/gc.rs         412   mark-sweep, root enumeration
  vm/io.rs         260   the trampolined IO machine (from M3)
  vm/tests.rs      461
```

`struct Vm` fields today:

```rust
struct Vm {
    chunk: usize, pc: usize, frame_base: usize,
    stack: Vec<Value>,
    continuations: Vec<Continuation>,
    binding_buffer: Vec<Value>,
    temporary_roots: Vec<Value>,
    io_current: Option<Value>,
    io_stack: Vec<IoFrame>,
    heap: Heap,
    globals: Vec<GlobalSlot>,
    nullary_ctors: NullaryCtorCache,
    bools: BoolCache,
}
```

```rust
pub enum Continuation {          // already heterogeneous
    Halt,
    CallerFrame { chunk: usize, pc: usize, frame_base: usize },
    PublishGlobalThenHalt { global_index: usize },
    PublishGlobalThenResume { global_index: usize, chunk: usize, pc: usize,
                              frame_base: usize },
}

pub enum IoFrame { Bind(Value) }         // added by M3

pub enum Value {                          // Copy
    Unit, Int(i64), Float(f64), Char(char),
    CtorFn { tag: u16, arity: u16 },
    FunctionRef { chunk: u32, arity: u16 },
    Obj(ObjId),
}

pub enum HeapObject {                     // Copy
    Closure { chunk: usize, captures: PayloadRef },
    PartialApp { chunk: usize, captures: PayloadRef, applied_args: PayloadRef },
    PartialCtor { tag: u16, arity: u16, applied_args: PayloadRef },
    Data0 { tag: u16 },
    Data1 { tag: u16, field: Value },
    Data2 { tag: u16, field0: Value, field1: Value },
    DataN { tag: u16, fields: PayloadRef },
    Str { bytes: ByteRef },
    IoAction(IoAction),
}
```

Two facts that drive the design below, both verified:

- **`Continuation` is already a heterogeneous frame stack**, not a plain call
  stack — it carries `PublishGlobalThen*` variants that mean "do this on
  return". Adding IO frames to it is a continuation of the existing design, not
  a new unification.
- **`io_stack` and `io_current` are separate `Vm` fields added by M3.** They are
  the anomaly, and I1 removes them. This supersedes M3's structure; M3 was
  correct to remove the Rust recursion and wrong (my specification's fault) to
  introduce a second stack.

---

## I1 One continuation stack

**Merge `IoFrame` into `Continuation` and delete `io_stack` / `io_current`.**

```rust
pub enum Continuation {
    Halt,
    CallerFrame { chunk: usize, pc: usize, frame_base: usize },
    PublishGlobalThenHalt { global_index: usize },
    PublishGlobalThenResume { global_index: usize, chunk: usize, pc: usize,
                              frame_base: usize },
    /// Apply this function to the value produced by the action below it.
    IoBind(Value),
    // Phase P adds IoCatch(Value) and IoScope; Phase J adds nothing here.
}
```

The current action becomes an ordinary interpreter register rather than a
distinct `Option<Value>` field — hold it in `stack` like any other value, or as
a single `io_current` register if that is simpler; **decide and document, but do
not keep both a register and a stack**.

**Why this is safe and cheap.** `PublishGlobalThenResume` already carries four
`usize`s, so it sets the enum's size; `IoBind(Value)` at 16 bytes does not
widen it. Add `const { assert!(size_of::<Continuation>() <= <measured>) }` after
the change so a future variant cannot silently grow the hot structure —
**measure the current size first and put the real number in**, do not guess.

**What this buys.** Unwinding to a handler (Phase P) or delivering interruption
(Phase J) becomes a single pop loop with no cross-structure depth bookkeeping.
GC root enumeration traces one stack instead of two. A future debugger gets one
ordered view of what a thread is doing.

Also audit every place that touches the interpreter re-entrantly:
`vm/call.rs`'s `call_value_for_result` and any builtin that applies a closure.
After this task the interpreter must be a single loop with no Rust-stack depth
proportional to program behaviour. `temporary_roots` exists because native code
holds `Value`s across allocation; where a continuation frame can hold the value
instead, prefer that and shrink `temporary_roots`'s role.

**Acceptance:** `grep -rn "io_stack\|IoFrame" crates/solveig-vm/` returns
nothing; a deeply nested chain through builtins and IO runs in constant native
stack (test on a thread with a deliberately small `stack_size`); goldens
byte-identical.

## I2 Split `Runtime` from `Process`

```rust
/// One green thread. Owns its stacks and its position; owns no heap memory.
pub struct Process {
    pub id: ProcessId,
    chunk: usize, pc: usize, frame_base: usize,
    stack: Vec<Value>,
    continuations: Vec<Continuation>,
    binding_buffer: Vec<Value>,
    temporary_roots: Vec<Value>,
    io_current: Option<Value>,
    status: ProcStatus,
    reductions_left: u32,
}

/// Shared across all processes. Outlives any single step.
pub struct Runtime {
    program: BytecodeProgram,
    heap: Heap,
    globals: Vec<GlobalSlot>,
    nullary_ctors: NullaryCtorCache,   // immutable after startup
    bools: BoolCache,                  // immutable after startup
    processes: Arena<Process>,
    run_queue: VecDeque<ProcessId>,
    io: IoSubsystem,
}

pub enum ProcStatus {
    Runnable, Running,
    Blocked(BlockReason),
    Finished(Value),
    Failed(RuntimeError),
}

pub enum BlockReason {
    Io(RequestId),
    Blackhole(GlobalIndex),   // see I5
    // Phase J adds Chan(ChanId) and Timer(Deadline)
}

pub enum StepOutcome {
    Yielded, Blocked, Finished(Value), Failed(RuntimeError),
}
```

The interpreter becomes a free function:

```rust
fn run(rt: &mut Runtime, proc: &mut Process) -> StepOutcome
```

not a method on a god object. That signature is what keeps the scheduler and
the interpreter separable, and it is the shape GHC's runtime uses (its
`StgThreadReturnCode` enumerates the same reasons a thread returns to the
scheduler: out of heap, timer expiry, blocked, finished, stack overflow — cite
the AOSA GHC chapter at `StepOutcome`).

Borrow discipline: `Process` is taken out of the arena for the duration of a
step (swap in a placeholder, or use `Arena::get_mut` with the id and take care
that `run` does not need to reach other processes — it does not). Decide and
document; do not reach for `RefCell`.

`nullary_ctors` and `bools` are immutable after startup — make that structurally
true so they are shared by `&` and cannot be accidentally mutated.

Root enumeration now spans every process. Structural task only; goldens
byte-identical.

## I3 Heap object layout for a copying collector

**Design before implementing. Write the design into `docs/vm.md` first.**

**Decision, locked:** the nursery is an **index-based slot range**, not a
bump-pointer arena with raw pointers. Allocation increments an index and writes
into `Vec<HeapObject>`; a minor collection copies survivors into
old-generation slots and rewrites references; the vacated slot holds a
forwarding entry during the copy.

*Rationale, so this is not relitigated:* allocation cost is the same (increment,
compare, write); a `Vec` is contiguous, so survivor locality is comparable; the
cost is fixed-size slots, since every slot is as large as the largest
`HeapObject` variant (`Data2` — measure it, do not guess). Estimated 20–30% more
nursery memory and proportionally more minor collections, which are cheap
because they are proportional to survivors. In exchange the collector is
**written entirely in safe Rust**, and `ObjId` stays a uniform index, which is
what makes precise rooting tractable and what CODE_GUIDE §4 requires. GC bugs
are non-deterministic and memory-corrupting; buying correctness for single-digit
percent is the right trade. Revisit only with a profile showing allocation
dominates (Phase O), and note that packing is contained to the heap module only
if nothing above assumes uniform slots — so do not let that assumption leak.

Required decisions, each recorded in `docs/vm.md`:

- **Forwarding.** During a minor collection a moved object's old slot must
  identify its new location. Add a `HeapObject::Forwarded(ObjId)` variant, or a
  parallel forwarding table. Prefer the variant: it cannot get out of sync.
- **`ObjId` semantics across a collection.** An `ObjId` denotes a slot in the
  current heap; the collector rewrites every root and every traced field, so
  ids are stable only *within* a collection cycle. State this loudly — anything
  caching an `ObjId` across a potential allocation is a bug.
- **Payload stores.** `PayloadStore` and `ByteStore` need nursery/old arenas
  too, copied on promotion. Otherwise they grow unboundedly while their owning
  objects are collected — the obvious trap.
- **`Data0`/`Data1`/`Data2` already inline their fields**; `DataN`, `Closure`
  and `PartialApp` use `PayloadRef`. Keep that split. Field access for the
  inline cases is one indirection; for the rest it is two, and that is a Phase O
  question, not this task's.

**Reference to cite:** Jones, Hosking & Moss, *The Garbage Collection Handbook*
ch. 4 (copying) and ch. 9 (write barriers); Appel, "Simple generational garbage
collection and fast allocation" (1989).

## I4 Generational collection

- **Nursery**: fixed slot count, bump index. The limit check **is** the safe
  point: to preempt, zero the limit so the next allocation check fails (GHC's
  trick — cite the AOSA chapter).
- **Minor collection**: copy nursery survivors to the old generation. Cost
  proportional to survivors.
- **Major collection**: reuse the existing mark-sweep over the old generation.
  No compaction yet; that needs a Phase O benchmark to justify.
- **Write barriers.** Needed only where an old object can come to reference a
  young one. **Today that set is empty**: all ordinary values are immutable and
  strictly evaluated. The exceptions are `GlobalSlot` transitioning to
  `Evaluated`, and — from Phase J — channel state. Enumerate the set explicitly
  in `docs/vm.md` under a heading that says *any task adding mutation must add
  its barrier here*. A barrier missing from that list is a correctness bug.
- **Testing.** `SOLVEIG_GC_STRESS=1` (collect at a low fixed allocation
  threshold) must pass the whole suite. Use `SOLVEIG_GC_THRESHOLD=1` only for
  deliberate collect-at-every-allocation debugging. Keep M2's post-collection
  heap-walk assertion. Add goldens that allocate enough to force many minor
  collections and at least one major.

**Acceptance:** full suite green under stress mode; goldens byte-identical; the
allocation benchmark improves (record the number even though O1 is later).

## I5 Blackholing global thunks

**This is needed even single-threaded, and it is easy to miss.**

`GlobalSlot` today is `Thunk | Evaluating | Evaluated`, and `Evaluating` is
reached only by a genuine cycle, so the VM panics. Once processes exist, a
process can force a global, block on IO *during* forcing, and let another
process reach the same `Evaluating` slot — which is not a cycle.

Required: `BlockReason::Blackhole(GlobalIndex)` plus a waiter list on the slot.
The forcing process publishes the value and wakes waiters. **The failure case
must be handled:** if the owner fails while others wait, transfer the failure to
every waiter rather than deadlocking. Genuine cycles are still detected — the
owner discovering its own blackhole — and produce a `RuntimeError`, not a panic.

Cite Marlow, Peyton Jones & Singh, "Runtime Support for Multicore Haskell"
(ICFP 2009), §"Thunks and blackholes".

## I6 Preemption and safe points

- Reduction counter on `Process`, decremented at calls, backward jumps and
  allocations. On exhaustion `run` returns `Yielded` with consistent state.
- **One definition of "safe point"**, used by preemption, GC rendezvous,
  interruption delivery (Phase J) and any future debugger. Do not grow a second
  notion.
- `SOLVEIG_REDUCTIONS=<n>`; pick a default and document how it was chosen.
- `SOLVEIG_SCHED_DETERMINISTIC=1`: fixed budget, strict FIFO run queue. Tests
  default to it (invariant I9).

## I7 Scheduler and `spawn`

Single OS thread. Loop: pop a runnable process, `run` it to a `StepOutcome`,
then re-queue, park, or retire.

`spawn : IO () -> IO ThreadId` as a builtin.

**Main-thread semantics (locked):** when the main thread finishes the program
exits and other threads are killed. A failed non-main thread reports to stderr
and does not kill the program; a failed main thread terminates with its error.
Document both; add goldens for both.

Tests: two spawned threads interleave with an asserted exact order under
deterministic mode; a spinning pure thread does not starve another; nested
spawn; 10,000 threads complete. Single-threaded goldens byte-identical.

## I8 Blocking IO off the scheduler thread

A small OS-thread pool. A process issues a request, becomes
`Blocked(Io(request_id))`, and the scheduler continues. A completion queue is
drained each scheduler iteration and wakes the waiting process.

**Results are converted to heap values on the scheduler thread.** Workers return
plain Rust data (`String`, `Vec<u8>`, `io::Error`); the scheduler allocates. The
heap is not thread-safe and must not become so.

Empty run queue with blocked processes → wait on the completion queue rather
than spin. Empty run queue with nothing blocked → deadlock; terminate with a
clear error, as GHC does.

`crossbeam-channel` is approved here if `std::sync::mpsc` cannot express the
select the scheduler needs (Phase J adds timers, at which point it must wait on
either a completion or a deadline).

## I9 Debugger forward-compatibility

Not building a debugger; preserving the ability to.

- Keep a bytecode-offset → source-span table, always on.
- Keep frame boundaries walkable in `Process`. Do not elide or collapse frames
  as an optimisation without recording that it forecloses stepping.
- A process must be stoppable at a safe point with its frame stack walkable.
- Write `docs/debugging-hooks.md`: what exists, what a future DAP would need.
  No DAP code.

## I10 `docs/vm.md`

The deliverable later phases are written against: value representation, object
layout and forwarding, `ObjId` semantics across collection, the eval/apply
convention, the continuation stack and its variants, the root set, **the write
barrier list**, generational design, `Runtime`/`Process` split, scheduler loop,
the single definition of safe point, and the invariants a contributor must not
break.

## Exit criteria

- One continuation stack; `io_stack`/`IoFrame` gone; interpreter is a single
  loop with no program-proportional Rust recursion.
- `Runtime`/`Process` split; `run` is a free function returning `StepOutcome`.
- Generational GC with an index-based nursery; whole suite green under
  `SOLVEIG_GC_STRESS=1`; write-barrier list documented.
- Blackholing correct including the owner-failure case.
- Preemption, deterministic mode, `spawn`, IO offload, deadlock detection.
- Debugger hooks preserved and documented.
- Golden run output byte-identical throughout.
- `docs/vm.md` and `docs/debugging-hooks.md` written.
