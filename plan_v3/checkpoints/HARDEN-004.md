# HARDEN-004 checkpoint

Implementation and documentation are complete. `ProcessId(u64)` is now a
monotonic runtime-local identity independent of reusable `ProcessSlot`
storage. `ProcessTable` owns the identity map, optional slots, and bounded free
list; stale ids are misses and cannot address a replacement process. Process
execution vectors start empty, terminal non-main processes are retired after
their outcomes are handled, indirectly failed blackhole waiters are swept,
and terminal `main` remains rooted through structured sibling shutdown.

`spawn` is the transactional admission boundary. The defaults are 65,536 live
processes and 256 MiB of deterministically accounted scheduler storage, with
positive-decimal `SOLVEIG_PROCESS_LIMIT` and
`SOLVEIG_SCHEDULER_MEMORY_LIMIT` overrides. Rejection leaves no child or queue
entry and raises catchable `ProcessExhausted` or `SchedulerExhausted`. Existing
per-process stack and heap limits remain independent. Decision #181 records
the identity, reclamation, accounting, and recovery contract.

Changed implementation files comprise the VM process/scheduler/value/GC/IO
integration, AST constructor roles, Prelude defects, and removal of the VM's
unused `la-arena` dependency. Regression files cover 10,000-thread retention,
slot reuse with stale interruption, transactional limit rejection, language-
level defect recovery, and defect goldens. VM/concurrency/error/Prelude docs,
ARCHITECTURE, TYPE_REGISTRY, LIBRARIES, the ADR index, and this task record now
describe the implemented surface.

Focused evidence is green: 69 active VM tests pass with one child fixture
ignored, strict VM all-target/all-feature Clippy passes, the two managed limit
tests are catchable, runtime golden shards pass, changed Solveig sources are
formatter-canonical, and no `.snap.new` exists. The fingerprint-bound
authoritative result is `plan_v3/evidence/HARDEN-004.toml`, produced by the
complete `vm-runtime` profile. Benchmarks were not run because no performance
claim is made. Exact closeout: run `cargo xtask agent verify`, then
`cargo xtask agent finish` without editing the verified tree.
