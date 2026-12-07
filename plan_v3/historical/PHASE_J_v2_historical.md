# Phase J — Concurrency surface: channels, exceptions, cancellation

Requires Phase I. This phase adds user-visible language features; goldens grow
rather than staying fixed, and each task adds its own cases.

References: Peyton Jones, Gordon, Finne, "Concurrent Haskell" (POPL 1996) for
the `forkIO`/`MVar` design and why a single blocking primitive suffices;
Marlow, Peyton Jones, Moran, Reppy, "Asynchronous Exceptions in Haskell"
(PLDI 2001) for cancellation and masking; Peyton Jones et al., "A semantics for
imprecise exceptions" (PLDI 1999) for why pure-code errors differ from IO
exceptions; `Control.Exception` and `Control.Concurrent.Async` documentation
for the API shapes being mirrored. See THEORY.md §Concurrency.

Locked from PLAN_OVERVIEW: typed channels (not mailboxes), structured
concurrency (not supervision trees), exceptions (not `Result`), no STM.

---

## J1 Channels: runtime primitive

- New heap object: `Chan { queue: VecDeque<Value>, capacity: Option<usize>,
  senders_waiting: VecDeque<(ProcessId, Value)>,
  receivers_waiting: VecDeque<ProcessId>, closed: bool }`.
  Note this is the **first mutable heap object**; the GC must trace the queue
  and the parked senders' pending values, and `docs/vm.md`'s root/trace
  documentation must be updated.
- Semantics:
  - `newChan : IO (Chan a)` — unbounded.
  - `newBoundedChan : Int -> IO (Chan a)` — capacity ≥ 1; `send` blocks when
    full (backpressure).
  - `send : Chan a -> a -> IO ()` — if a receiver is waiting, hand the value
    directly and wake it; else enqueue (or block if bounded and full).
  - `recv : Chan a -> IO a` — if the queue is non-empty, take; else block.
  - `tryRecv : Chan a -> IO (Maybe a)` — never blocks.
  - `closeChan : Chan a -> IO ()`, and `recv` on a closed, empty channel
    raises `ChannelClosed`. **Decide and document**: does `send` on a closed
    channel raise or silently drop? Recommended: raise.
  - Fairness: waiters are FIFO. Document it; it matters for determinism.
- `BlockReason` gains `Chan(ChanId)`.
- Typing: `Chan` is a compiler-known abstract type constructor of kind
  `* -> *`, registered in `PrimTys` like `IO`.
- Tests (deterministic mode): ping-pong between two threads; producer/consumer
  with a bounded channel demonstrating backpressure; `tryRecv` on empty;
  close-then-recv raises; 100 producers/1 consumer conserves all messages;
  a channel value shared by three threads.

## J2 Prelude concurrency abstractions

Written in Solveig, on top of J1 — no new runtime primitives.

- `MVar a` as a bounded channel of capacity 1: `newMVar`, `newEmptyMVar`,
  `takeMVar`, `putMVar`, `modifyMVar`.
- `Semaphore`, `newSem`, `waitSem`, `signalSem`.
- `forkAll : [IO ()] -> IO [ThreadId]`, `mapConcurrent`.
- Document in `docs/concurrency.md` which primitives are runtime and which are
  library — users should prefer the library layer.

## J3 Exceptions: the model

Follow GHC's structure, simplified because Solveig has no existential types.

- `IOError` is a **closed ADT** in the prelude:
  `FileNotFound String | PermissionDenied String | InvalidPath String |
   EndOfInput | ChannelClosed | ThreadKilled | UserError String |
   OtherIOError String` (extend as Phase L adds primitives; every new failing
  primitive must map to a variant, never to `OtherIOError` as a lazy default).
- Primitives: `throwIO : IOError -> IO a`,
  `catch : IO a -> (IOError -> IO a) -> IO a`,
  `try : IO a -> IO (Result IOError a)` (prelude, on `catch`),
  `finally : IO a -> IO b -> IO a`,
  `bracket : IO a -> (a -> IO b) -> (a -> IO c) -> IO c` (prelude).
  `Result e a` goes in the prelude if it is not already there.
- Runtime representation: `io_stack` gains `IoFrame::Catch(handler)`. Raising
  unwinds `io_stack` to the nearest `Catch`, discarding `Bind` frames; if none
  exists, the thread fails.
- **Pure-code errors** (division by zero, incomplete pattern match, explicit
  `error : String -> a`): these correspond to GHC's *imprecise* exceptions.
  Decision to make and document: recommended is that they are raised as
  `IOError::UserError`/a dedicated variant at the point the VM detects them
  and are catchable by `catch`, with the documented caveat that evaluation
  order determines *which* error surfaces when several are possible. Do not
  attempt GHC's full imprecise-exception semantics.
- Interaction with `bracket` and channels: a thread failing while holding a
  channel does not corrupt it (channels have no ownership) — state that
  explicitly in the docs.
- Tests: catch a file-not-found; `finally` runs on both success and failure;
  `bracket` releases on exception; nested catch picks the innermost; an
  uncaught exception in a spawned thread does not kill the program (per I5)
  but is reported; `try` returns `Err` with the right variant; catching a
  division by zero.

## J4 Cancellation and asynchronous delivery

Needed by `timeout` and `race`.

- `killThread : ThreadId -> IO ()` delivers a `ThreadKilled` exception
  asynchronously to the target thread.
- Delivery happens **at a safe point** (allocation, call, backward jump — the
  same points as preemption). A thread blocked on a channel or IO is woken
  with the exception instead of a value. Follow the PLDI 2001 paper's model
  for where delivery is legal.
- `mask : ((IO a -> IO a) -> IO b) -> IO b` — deferred unless `bracket`'s
  correctness demands it. **It probably does**: without masking, an async
  exception can arrive between acquiring a resource and installing the
  release handler. Implement a minimal `mask`/`uninterruptibleMask` pair, or
  document precisely why `bracket` is safe without it. Do not hand-wave this;
  it is the classic subtle bug in this area.
- Tests: kill a spinning thread; kill a thread blocked on `recv`; `bracket`
  releases when killed mid-body; masked region defers delivery until exit.

## J5 Structured concurrency combinators

Prelude code over J1/J3/J4, mirroring the `async` library:

- `withThread : IO a -> (ThreadId -> IO b) -> IO b` — child is killed when the
  body exits, however it exits.
- `race : IO a -> IO b -> IO (Either a b)` — first to finish wins, the loser
  is killed.
- `concurrently : IO a -> IO b -> IO (Pair a b)` — both run; if either throws,
  the other is killed and the exception propagates.
- `timeout : Int -> IO a -> IO (Maybe a)` — needs a timer (see J6).
- Rule to document: a child thread never outlives the scope that created it.
- Tests: `race` returns the fast side and the slow side is dead; an exception
  in one side of `concurrently` kills the other and propagates; nested scopes.

## J6 Timers

- `sleep : Int -> IO ()` (milliseconds), implemented as a scheduler-level
  timer queue, not by blocking a worker thread: the process transitions to
  `Blocked(Timer(deadline))` and the scheduler wakes it. When the run queue is
  empty, the scheduler sleeps until the earliest deadline or an IO completion.
- Deterministic mode: **virtual time** — the scheduler advances a logical clock
  to the earliest deadline when nothing is runnable, so timer tests are
  reproducible and instant. This is important; do not test timers with real
  sleeps (invariant I9).
- Tests: `sleep` orders two threads deterministically under virtual time;
  `timeout` fires; `timeout` does not fire when the action is fast.

## J7 Documentation and examples

- `docs/concurrency.md`: the model (green threads, shared heap, typed
  channels), the primitives, the structured combinators, the exception rules,
  fairness and determinism notes, and a "how to test concurrent Solveig code"
  section.
- A worked example project under `examples/`: a concurrent worker pool that
  reads a work list, processes items across N threads through a bounded
  channel, collects results, and handles failures with `try`. Add it to the
  golden runner with deterministic scheduling.

## Exit criteria

- Channels, exceptions, cancellation, structured combinators and timers all
  work with deterministic tests.
- No test uses a real sleep for synchronization.
- `docs/concurrency.md` and the worker-pool example exist and are covered.
- All prior suites still green.
