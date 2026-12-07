# PARALLELISM_NOTE.md — why parallelism is deferred, and how to add it later

Phase K (multi-capability shared-heap parallelism) is **cancelled**. This note
records the reasoning and the constraints that keep the option open, so the
analysis does not have to be redone.

## Why deferred

The owner's workloads — a concurrent downloader, a web service, file
processing, an interpreter — need *concurrency*, not parallelism. Many
connections blocking on IO are handled by green threads on one OS thread; that
is the entire premise of Node and asyncio. File processing across cores is
embarrassingly parallel and can be done with `runProcess` and a shell loop
today.

Shared-heap parallelism, by contrast, is the most expensive and most dangerous
work in the whole plan: concurrent allocation, per-capability nurseries,
stop-the-world safe-point rendezvous, atomic blackholing of global thunks, work
stealing, and a GC that must be correct under every interleaving. GC bugs are
non-deterministic, memory-corrupting, and appear under load rather than in
tests.

## Why the option stays open

Solveig's data is immutable, so **sharing versus copying is not observable**.
A receiving thread cannot construct an experiment distinguishing "I got a
pointer" from "I got a copy". Parallelism is therefore a pure performance
decision that can be made later without invalidating any program written
before it.

## The three rules that must hold

Phase I already requires these; they are restated here because violating them
is what would foreclose the option:

1. **No VM state in statics or globals.** (Also CODE_GUIDE §6.)
2. **`Value` and `ObjId` are meaningful only alongside their own heap.** No
   code may assume a `Value` is portable between runtimes.
3. **`Runtime` owns everything shared.** Nothing reachable from a `Process`
   except through it. If a cache or table drifts outside `Runtime`, it becomes
   a shared-mutable problem later.

## The options, when the time comes

**Isolated runtimes (recommended).** N `Runtime` instances, one per OS thread,
each with its own heap, globals and scheduler; channels crossing a boundary
copy. Needs: a `copy_value(from, to, value)` function preserving internal
sharing via a source→destination map (a few hundred lines), cross-runtime
channel routing, and a way to start and join runtimes. No concurrent GC, no
blackholing, no atomics. The bytecode program, builtin registry and string
constant pool are immutable after compilation and shared by reference.
Costs: large messages are copied; top-level constants are evaluated once per
runtime.

**A narrow `parallelMap` primitive.** If all that is ever wanted is "process
10,000 items across 8 cores", a fan-out/fan-in primitive farming *pure* work to
a pool of minimal runtimes is much less than general parallelism — no
long-lived isolation, no cross-runtime channels. A good first version even if
more follows.

**BEAM-style per-green-thread heaps.** Isolated heaps per green thread, work
stealing across cores, a shared region for large immutable data. The most
proven design for this language shape and the most uniform model, but it
changes message passing to copy between *all* threads, not just across cores,
and it needs the shared region for globals with a one-way reference discipline
(process heaps may point into the shared region; never the reverse).

**Shared heap (what v2 planned).** Highest performance for workloads over a
large shared immutable structure — parallel graph algorithms, many cores
querying one big index. This is the one case the other options genuinely lose,
and it is the one case none of the owner's stated programs need. Choosing
isolated first does foreclose this without a heap and GC redesign; that is a
deliberate, recorded trade.
