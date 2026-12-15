# ADR-0181 — Stable process identities and reusable execution slots

Date: 2026-12-11  
Status: accepted  
Task: HARDEN-004

## Context

The VM represented `ProcessId` as an index into an append-only dense arena.
Every process eagerly reserved 4,096 `Value` stack entries, 512 continuation
entries, and two smaller scratch vectors. Terminal processes and their vector
capacities remained in the arena for the lifetime of the runtime. Ten thousand
trivial completed threads therefore retained roughly 162 MiB of additional
peak resident memory.

Reusing arena indices directly would reduce retention but make an old
language-level `ThreadId` capable of interrupting an unrelated later process.
Encoding a generation counter into identity bits would violate the repository
rule that ids carry no associated data. The scheduler also needed explicit,
catchable admission limits rather than host allocation failure.

## Decision

`ProcessId` is a monotonic runtime-local `u64` newtype. A private
`ProcessTable` maps each live identity to a typed `ProcessSlot`; optional slots
and a bounded free list own the reusable physical storage. Retiring a process
removes the identity mapping and returns only the slot. Identities are never
reused and encode neither slot nor generation, so a stale `ThreadId` lookup is
a harmless miss.

All process-owned vectors begin at zero capacity and grow on demand. After a
non-main process reaches a terminal state, the scheduler reports or otherwise
handles its outcome, drops the process, and returns its slot. A sweep also
reclaims waiters made terminal indirectly by blackhole-owner failure. Terminal
`main` remains in the table through structured sibling shutdown because its
result may be the only GC root for the returned value.

`spawn` is the transactional resource-admission boundary. The runtime defaults
to 65,536 live processes and 256 MiB of accounted scheduler storage, overridable
with positive decimal `SOLVEIG_PROCESS_LIMIT` and
`SOLVEIG_SCHEDULER_MEMORY_LIMIT` values. Accounted storage comprises process
slots, stable-id mapping capacity, the free-slot list, the run queue, and all
live execution-vector capacities. If allocation would cross either limit, the
runtime creates no child and resumes the existing defect unwind with
`ProcessExhausted` or `SchedulerExhausted`. Existing per-process stack and heap
limits remain independent.

## Consequences

Completed children promptly release their stacks, continuations, scratch
roots, and terminal values. Scheduler metadata grows to the peak admitted live
process count and is then reused; the process-count ceiling bounds that peak.
Thread identity no longer exposes storage layout, and interruption remains
safe across arbitrary slot reuse.

The scheduler-storage limit is a deterministic runtime accounting measure, not
an allocator RSS promise. It is checked where recovery is transactional and
catchable: before `spawn` returns a new id. HARDEN-005 may extend total runtime
resource accounting beyond scheduler-owned process storage without changing
this identity or lifecycle design.
