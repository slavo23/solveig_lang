# ADR-0180 — Owned blocking IO and bounded runtime shutdown

Date: 2026-12-10  
Status: accepted  
Task: HARDEN-003

## Context

The scheduler can cancel a blocked Solveig process by replacing its IO-request
owner with a tombstone, but the original blocking host call may still be
running. The original worker pool borrowed the embedding API's input and output
streams and used scoped host threads. Consequently every worker had to join
before execution could return. A child blocked in `readLine` could therefore
keep an already completed `main` alive, and the same terminal worker could not
perform later output while input was blocked. Ordinary filesystem and system
resolver calls have the same portability constraint: Rust and the supported
host APIs provide no general way to cancel a call already inside the kernel or
resolver.

Detaching a thread that retains a borrowed stream would be unsound. Pretending
that every blocking host call is cancellable would also be incorrect. The IO
boundary must instead distinguish operations with a real cancellation protocol
from owned operations that may be safely abandoned.

## Decision

The VM accepts owned, `Send + 'static` host streams at its streaming execution
boundary. Terminal input, ordered terminal output, and a finite general
blocking pool use separate worker queues. Ordinary blocking workers own every
value they can retain, including their host handles and uniquely owned streams;
they never retain VM values, heap references, or caller borrows. Cancelling one
of their requests tombstones the request immediately. Runtime shutdown asks an
idle worker to flush and stop, but may detach a worker that is still inside an
uncancellable host call. A late completion is harmless because its receiver
and request owner have gone away.

Strict child-process execution retains an explicit cancellation channel and a
scoped worker: shutdown terminates and reaps the direct child before that
worker joins. Live scoped processes retain their manager-and-pipe protocol.
Sockets and TLS remain on the readiness event loop, where cancelling removes
the exact registration and shutdown closes the side table before joining the
loop. HTTP retains its positive whole-request deadline in addition to owned
worker isolation. No second VM scheduler, async runtime, global generator, or
unbounded per-request thread creation is introduced.

Successful, failed, interrupted, and explicitly exited `main` outcomes all
enter the same structured sibling-shutdown path. Each sibling is interrupted
once; its installed cleanup is drained before the host result is returned.

## Request shutdown contract

| Request family | Execution class | Cancellation and shutdown contract |
| --- | --- | --- |
| `Print`; `stdout`/`stderr` handle put, flush, buffering, and close | One ordered worker owning each output stream | Cancellation tombstones the request. Shutdown flushes an idle worker; a writer stuck in a host call is safely isolated and may be detached. Input can never occupy this queue. |
| `ReadLine`; `stdin` handle line/content/byte reads and EOF queries | Dedicated input worker owning the reader | Cancellation tombstones the request and never waits for the host read. The worker may be detached, so a never-returning input cannot retain caller memory or runtime teardown. |
| Whole-file reads/writes; file-handle open/read/write/flush/close; filesystem metadata, directory, mutation, and atomic replacement | Finite general owned-worker pool with per-handle affinity | Host filesystem calls are not portably cancellable. Cancellation discards their eventual result; shutdown flushes idle handles and safely detaches a worker still inside host IO. |
| `SecureRandomBytes`; `ResolveHost` | Finite general owned-worker pool | Host entropy and system resolver calls are not assumed cancellable. Cancellation and shutdown safely abandon owned work and discard late completion. |
| Strict `Http`; `OpenHttp`; HTTP-body handle reads and close | General owned worker plus mandatory positive whole-request deadline | The configured deadline bounds transport work; cancellation also tombstones the language request. Owned isolation remains the shutdown fallback for a host implementation that returns late. |
| `Process` and `StartProcess` | Explicitly cancellable scoped process worker | Cancellation sends `ProcessSignal::Cancel`; the worker terminates and unconditionally reaps any direct child before completion/join. Spawn setup observes a cancellation already queued. |
| Streaming-process read/write/close/wait/terminate | Per-process manager and bounded pipe-command workers | Each request has an explicit cancel command. Closing or runtime shutdown closes pipes, terminates a live direct child, waits for it, and joins the resource threads. |
| TCP connect/listen/accept/send/receive/close; UDP bind/send/receive; TLS upgrade and records | Nonblocking readiness event loop | Cancellation removes the exact pending registration; operations retry only after readiness. Runtime shutdown closes all sockets and joins the loop. |
| Streaming HTTP upload start/demand/supply/read/close | Upload resource thread with HTTP deadline and explicit request cancellation | Cancellation wakes the upload protocol and discards late demand/data. Close and runtime shutdown signal, finish, and join the resource thread. |
| Runtime-local arguments, environment, program name, and logical cwd queries | Scheduler-local, no host wait | These actions complete immediately and need no cancellation. `setCurrentDirectory` performs only the canonicalization request on the general pool; the logical state update is scheduler-local. |

Every blocking-pool admission remains finite. Request ids are released only
after a completion is consumed; a cancelled request may keep its tombstone
until a late completion or runtime destruction, but it can never wake a new
owner.

## Consequences

Normal completion no longer depends on EOF arriving at standard input, and a
cancelled input read cannot delay or poison terminal output. Filesystem, DNS,
entropy, terminal, and HTTP host calls have a truthful portability story:
operations without a cancellation primitive are isolated behind ownership,
while resources with stronger protocols retain deterministic cleanup.

The streaming embedding boundary now transfers stream ownership. Embedders
that need captured output can supply a channel-backed writer, as the built-in
capture API does. This deliberate pre-release API correction is required for
sound detachment; a borrowed `BufRead` or `Write` cannot outlive a call safely.
