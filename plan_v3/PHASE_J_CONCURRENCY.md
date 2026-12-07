# Phase J — Concurrency: channels, interruption, timers, sockets

Requires Phase I (processes, scheduler, IO offload) and Phase P (the `IO e a`
error model, so channel operations have the right signatures).

Locked: typed channels not mailboxes (decision 14); structured concurrency not
supervision (15); blocking style not async/await (26); one OS thread,
parallelism deferred (25).

**Read first:** Marlow, Peyton Jones, Moran & Reppy, "Asynchronous Exceptions in
Haskell" (PLDI 2001) — **required before J2**; Peyton Jones, Gordon & Finne,
"Concurrent Haskell" (POPL 1996); `Control.Concurrent.Async` docs for combinator
shapes. Cite each at the implementing function.

---

## Expected architecture

The split that matters: **the runtime provides only what cannot be expressed in
the language; everything else is prelude code.**

```
runtime primitives (solveig-vm builtins)
    newChan, newBoundedChan, send, recv, tryRecv, closeChan
    spawn, killThread, mask, sleep
prelude library (Solveig source, lib/prelude after Phase S)
    withThread, race, concurrently, timeout, mapConcurrent, forkAll
```

**`MVar` and semaphores are deliberately NOT provided** (decision 28 —
surface-area discipline). Channels already solve those problems. Revisit only if
a real program demonstrably needs them.

Ownership, stated explicitly:

- A `Chan` is a **heap object** owned by the heap, referenced by `Value`s in any
  number of processes.
- **Wait queues live in the scheduler, not in the channel.** This is what lets
  one process block on a channel and another on IO through one mechanism, and it
  keeps the GC's job simple: the channel traces its queued values, the scheduler
  traces its waiters.
- `BlockReason` gains `Chan(ChanId)` and `Timer(Deadline)`.

## J1 Channels

New heap object:

```rust
Chan {
    queue: PayloadRef,        // queued values, FIFO
    capacity: Option<u32>,    // None = unbounded
    closed: bool,
}
```

Parked senders' pending values and the waiter lists live in the scheduler,
keyed by `ChanId`.

**This is the first mutable heap object.** Consequences that must be handled in
this task, not later:

- **Write barrier.** Mutating a channel's queue can make an old object reference
  a young one. Add the barrier and add the entry to `docs/vm.md`'s barrier list
  (Phase I task I4 established that list precisely for this moment).
- **Tracing.** The collector must trace the queue *and* the scheduler's parked
  sender values. Verify under `SOLVEIG_GC_STRESS=1` with a test that fills a
  channel, forces collection, then drains it and checks every value.

Semantics, each with a golden:

- `newChan : forall e a. IO e (Chan a)`,
  `newBoundedChan : forall e a. Int -> IO e (Chan a)` (decision #91 applies
  #89's contextual-error rule; invalid capacity raises an `Error` defect;
  capacity 0 is not a rendezvous channel).
- `send : Chan a -> a -> Task ()` — hand directly to a waiting receiver if one
  exists, else enqueue, else (bounded and full) block.
- `recv : Chan a -> Task a` — take if non-empty, else block.
- `tryRecv : Chan a -> Task (Maybe a)` — never blocks.
- `closeChan : Chan a -> Task ()`. `recv` on a closed empty channel raises
  `ChannelClosed`; **`send` on a closed channel raises** (decided).
- **Waiters are FIFO.** Document it; determinism depends on it.

`Chan` is a compiler-known abstract type constructor of kind `* -> *`,
registered in `PrimTys` alongside `IO`.

Tests, deterministic mode: ping-pong between two threads; bounded
producer/consumer demonstrating backpressure; `tryRecv` on empty; close-then-recv
raises; 100 producers and 1 consumer conserve every message; a channel shared by
three threads; the GC test above.

## J2 Interruption and cancellation

`killThread : ThreadId -> Task ()` delivers interruption at the target's next
**safe point** — the same definition established in Phase I task I6, not a new
one. A process blocked on a channel, a timer or IO is woken with the
interruption instead of a value.

Representation: an `interrupted: Option<Interruption>` flag on `Process`,
checked where the reduction counter is checked.

**`mask` is required, and this must not be hand-waved.** Without it an
interruption can arrive between acquiring a resource and installing the release
handler, so `bracket` cannot be made safe. Implement `mask` as a depth counter
on `Process`: while non-zero, delivery is deferred; on reaching zero, a pending
interruption is delivered. `uninterruptibleMask` additionally prevents blocking
operations from being interruptible — implement it only if `bracket`'s cleanup
path needs it, and record the reasoning either way.

Read the PLDI 2001 paper's treatment of where delivery is legal before writing
this. Cite it at the delivery check.

Tests: kill a spinning pure thread; kill a thread blocked on `recv`; kill one
blocked on `sleep`; `bracket` releases when killed mid-body; a masked region
defers delivery until exit; nested masks.

## J3 Timers and virtual time

`sleep : Int -> Task ()` (milliseconds) via a scheduler timer queue. The process
parks with `Blocked(Timer(deadline))`; it does not occupy a worker thread.

The scheduler now waits on **either** an IO completion **or** the earliest
deadline — this is where `crossbeam-channel`'s select earns its place if
`std::sync::mpsc` cannot express it.

**Virtual time in deterministic mode.** When nothing is runnable, the scheduler
advances a logical clock to the earliest deadline rather than sleeping, so timer
tests are instant and reproducible. **No test may use a real sleep** (invariant
I9). This is not optional polish: without it, every `timeout` and `race` test is
flaky and slow.

## J4 Structured combinators

Prelude code over J1–J3. No new runtime primitives.

- `withThread : IO e a -> (ThreadId -> IO e b) -> IO e b` — the child is killed
  when the body exits, however it exits.
- `race : IO e a -> IO e b -> IO e (Either a b)` — the loser is killed.
- `concurrently : IO e a -> IO e b -> IO e (Pair a b)` — either failing kills the
  other and propagates.
- `timeout : Int -> IO e a -> IO e (Maybe a)`.

**Rule to document:** a child thread never outlives the scope that created it.

Each of these is `bracket` plus `killThread` plus a channel; if one of them
needs a new primitive, that is a signal the primitive set is wrong — stop and
report rather than adding one quietly.

## J5 Non-blocking sockets

TCP only: `connect`, `listen`, `accept`, `sendBytes`, `recvBytes`,
`closeSocket`, all returning `Task`. All go through Phase I's offload path.
The concrete surface is `connect : String -> Int -> Task Socket`,
`resolveHost : String -> Task String` (added for J6's real-network demo;
blocking DNS uses the Phase I worker pool),
`listen : Int -> Task (Pair Socket Int)` (the second field reports an
OS-assigned port), `accept : Socket -> Task Socket`, `sendBytes : Socket ->
Bytes -> Task ()`, `recvBytes : Socket -> Int -> Task Bytes`, and
`closeSocket : Socket -> Task ()` (decision #96).

**Many processes must be able to block on different sockets simultaneously.**
A thread-pool-per-blocked-socket does not scale past the pool size. Before
writing code, measure what the acceptance program (J6) needs. If the pool
cannot support it, an event loop (`mio` or `polling`) is the alternative — that
is a dependency addition requiring a DECISIONS entry and owner approval.
**Raise it before writing code, not after.**

The socket's OS resource lives in a **side table keyed by `SocketId`**, not
inline in the heap object, for the same reason as handles in Phase L: the
copying collector moves objects, and file descriptors must not be tied to a
moving slot. Explicit `closeSocket`; no finalizers.

Tests: echo server and client in one program on an OS-assigned port (port 0),
server in a spawned thread; connecting to a closed port raises the right error;
many concurrent clients.

## J6 Acceptance program: concurrent downloader

**The phase is not done until this exists in `examples/` and is golden-tested.**

A program that fetches several resources concurrently through a bounded-channel
worker pool, processes the results, reports progress, and handles failures with
`catchError` rather than dying.

**TLS decision, required before starting J6.** Almost everything worth
downloading is HTTPS, and TLS means a real dependency. Options in order of
preference:

1. **Plain HTTP against a test server spawned by the test itself.** Keeps the
   phase dependency-free, keeps the golden hermetic, and still exercises every
   concurrency path. Recommended.
2. `rustls`-backed TLS builtins — a genuine dependency with real surface
   (certificates, verification, error variants). Defer unless the owner wants
   real-world downloads now.
3. Shell out to `curl` via `runProcess` (Phase L) — pragmatic, but then the
   acceptance program is not really about Solveig's IO.

Record the choice in DECISIONS.md before starting. **The golden must be
hermetic: no network access during `cargo test`.**

## J7 Documentation

`docs/concurrency.md`: the model (green threads, one OS thread, shared heap,
typed channels), which primitives are runtime and which are library, the
interruption and masking rules, fairness and determinism, and how to test
concurrent Solveig code.

## Exit criteria

- Channels, interruption with masking, timers, combinators and sockets all work
  with deterministic tests.
- The channel write barrier is in `docs/vm.md`'s list; the GC-under-load channel
  test passes under stress mode.
- No test uses a real sleep or real network.
- The downloader example exists, is golden-tested and is documented.
