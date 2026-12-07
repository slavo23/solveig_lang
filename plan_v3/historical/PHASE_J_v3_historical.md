# Phase J — Concurrency: channels, interruption, sockets

Requires I and P. Green threads already exist (I6); this phase gives them a
language surface and the IO they need to be useful.

Locked: typed channels (not mailboxes), structured concurrency (not
supervision), blocking style (not async/await), one OS thread (parallelism
deferred — PARALLELISM_NOTE.md).

References: Peyton Jones, Gordon, Finne, "Concurrent Haskell" (POPL 1996);
Marlow, Peyton Jones, Moran, Reppy, "Asynchronous Exceptions in Haskell"
(PLDI 2001) — **required before J3**; `Control.Concurrent.Async` for the
combinator shapes.

## Expected architecture

Channels are runtime objects, so they live in `solveig-vm` beside the heap — not
in a new crate. The user-facing API is prelude code (`lib/prelude` after Phase
S) over a small set of builtins; the structured combinators
(`withThread`, `race`, `concurrently`, `timeout`) are **prelude code, not
runtime primitives**. That split is the point: the runtime provides the minimum
that cannot be expressed in the language, and everything else is a library.

```
runtime primitives (solveig-vm builtins)
  newChan, newBoundedChan, send, recv, tryRecv, closeChan
  spawn, killThread, sleep
prelude library (Solveig source)
  MVar-free by decision; withThread, race, concurrently, timeout,
  mapConcurrent, forkAll
```

Ownership: a `Chan` is a heap object owned by the heap, referenced by `Value`s
in any number of processes. It is the **first mutable heap object**, so it needs
a write-barrier entry (Phase I task I4's documented list) and the collector must
trace both its queue and the pending values held by parked senders. Update
`docs/vm.md`'s barrier list in the same task — a barrier missing from that list
is a correctness bug.

`BlockReason` gains `Chan(ChanId)` and `Timer(deadline)`; the scheduler owns the
wait queues, not the channel. Keeping wait-queue ownership in the scheduler is
what lets one process block on a channel and another on IO without two
mechanisms.

## J1 Channels

- Heap object: `Chan { queue, capacity: Option<usize>, senders_waiting,
  receivers_waiting, closed }`. **The first mutable heap object** — it needs a
  write barrier (I4's list) and the GC must trace the queue and parked senders'
  pending values. Update `docs/vm.md`.
- API: `newChan : IO Never (Chan a)`, `newBoundedChan : Int -> …`,
  `send : Chan a -> a -> Task ()`, `recv : Chan a -> Task a`,
  `tryRecv : Chan a -> Task (Maybe a)`, `closeChan`.
- Semantics: direct handoff to a waiting receiver where possible; `send` blocks
  when a bounded channel is full; `recv` on a closed empty channel raises
  `ChannelClosed`; **`send` on a closed channel raises** (decided). Waiters are
  FIFO; document it, since determinism depends on it.
- `Chan` is a compiler-known abstract constructor of kind `* -> *`.
- Tests (deterministic mode): ping-pong; bounded producer/consumer showing
  backpressure; `tryRecv` on empty; close-then-recv; 100 producers/1 consumer
  conserving all messages; a channel shared by three threads.

## J2 Interruption and cancellation

- `killThread : ThreadId -> Task ()` delivers interruption at the next safe
  point. A thread blocked on a channel or IO is woken with the interruption
  rather than a value.
- `bracket` must release on interruption. **Masking**: without it, an
  interruption can arrive between acquiring a resource and installing the
  release handler. Implement a minimal `mask`/`uninterruptibleMask`, or
  document precisely why `bracket` is safe without it. **Do not hand-wave
  this** — it is the classic subtle bug in this area, and the PLDI 2001 paper
  exists for exactly this reason.
- Tests: kill a spinning thread; kill a thread blocked on `recv`; `bracket`
  releases when killed mid-body; a masked region defers delivery.

## J3 Timers

- `sleep : Int -> Task ()` (milliseconds) via a scheduler timer queue — the
  process parks, it does not occupy a worker.
- **Virtual time in deterministic mode**: when nothing is runnable the
  scheduler advances a logical clock to the earliest deadline, so timer tests
  are instant and reproducible. No test may use a real sleep (invariant I9).

## J4 Structured combinators

Prelude code over J1–J3:

- `withThread : IO e a -> (ThreadId -> IO e b) -> IO e b` — child killed when
  the body exits, however it exits.
- `race : IO e a -> IO e b -> IO e (Either a b)` — loser killed.
- `concurrently : IO e a -> IO e b -> IO e (Pair a b)` — either failing kills
  the other and propagates.
- `timeout : Int -> IO e a -> IO e (Maybe a)`.
- Rule to document: a child thread never outlives the scope that created it.
- **`MVar` and semaphores are deliberately NOT provided** (surface-area
  discipline, decision 28): channels already solve those problems. Revisit only
  if a real program demonstrably needs them.

## J5 Non-blocking sockets

- TCP client and server: `connect`, `listen`, `accept`, `sendBytes`,
  `recvBytes`, `closeSocket`, all returning `Task`.
- All go through I7's offload path. **Many threads must be able to block on
  different sockets simultaneously.** If the worker pool cannot support that at
  the scale the acceptance program needs, an event loop (`mio` or equivalent)
  is the alternative — that is a dependency addition requiring a DECISIONS
  entry and owner approval. **Raise it before writing code, not after.**
- Tests: echo server and client in one program on an OS-assigned port (port 0),
  server in a spawned thread; connecting to a closed port raises the right
  error; many concurrent clients.

## J6 Acceptance program: concurrent downloader

The phase is not done until this exists in `examples/` and is golden-tested.

- A program that fetches several resources concurrently through a bounded
  channel worker pool, processes the results (parse, count, aggregate), reports
  progress, and handles failures with `catchError` rather than dying.
- **TLS decision, needed before this task starts.** Almost everything worth
  downloading is HTTPS, and TLS means a real dependency. Three options, in
  order of preference:
  1. **Plain HTTP against a local test server** spawned by the test itself.
     Keeps the phase dependency-free, tests hermetically, and still exercises
     every concurrency path. Recommended.
  2. `rustls`-backed TLS builtins — a genuine dependency and a meaningful
     amount of surface (certificates, verification, error variants). Defer to
     Phase L or later unless the owner wants real-world downloads now.
  3. Shell out to `curl` via `runProcess` (Phase L) — pragmatic, but makes the
     acceptance program not really about Solveig's IO.
  Record the choice in DECISIONS.md before starting J6.
- Whatever the choice, the golden test must be hermetic: no network access
  during `cargo test`.

## J7 Documentation

`docs/concurrency.md`: the model (green threads, one OS thread, shared heap,
typed channels), primitives versus library, interruption rules, fairness and
determinism, and how to test concurrent Solveig code.

## Exit criteria
- Channels, interruption, timers, combinators and sockets all working with
  deterministic tests.
- No test uses a real sleep or real network.
- The downloader example exists, is golden-tested, and is documented.
