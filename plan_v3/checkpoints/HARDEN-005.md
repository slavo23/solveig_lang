# HARDEN-005 checkpoint

## Audit and contract

The audit confirmed that `SOLVEIG_HEAP_LIMIT` counts live `HeapObject` slots
only. A slot is 48 bytes, but variable storage is owned by the heap's separate
payload, byte, and big-integer stores, so one large `String`, `Bytes`, `DataN`,
closure environment, channel queue, or `BigInt` can currently evade that
limit.

The implementation will replace that ambiguous slot count with a managed-heap
byte budget named `SOLVEIG_MANAGED_HEAP_LIMIT_BYTES`. Its logical live-set
accounting has one canonical owner for each byte:

| Resource | Canonical owner | Budget |
| --- | --- | --- |
| Object header/inline fields | live `HeapObject` | managed heap |
| Closure, constructor, partial-application, and channel values | the owning object's `PayloadRef` | managed heap |
| UTF-8 text and immutable bytes | the owning object's `ByteRef` | managed heap |
| Big-integer value and magnitude | the owning object's `BigIntRef` | managed heap |
| Process stacks, continuations, bindings, roots, process table, run queue | scheduler/process storage | `SOLVEIG_SCHEDULER_MEMORY_LIMIT` and `SOLVEIG_PROCESS_LIMIT` |
| Bounded file/network/process buffers | IO request, handle, socket, or scoped child that owns the host allocation | operation-specific limit; not managed heap |
| Worker threads, sockets, files, child processes | `IoSubsystem` handle/request tables | explicit lifecycle/count or OS limit; not managed heap |

Accounting uses logical live bytes rather than `Vec` capacity or transient GC
copies. Nursery-to-old promotion therefore transfers ownership without double
counting. A full collection precedes a retained-live-set exhaustion defect.
Any single variable-size managed value that cannot fit the whole budget is
rejected before publishing its heap object; fallible reservation is used where
Rust exposes it. Host-side arithmetic intermediates (notably `num_bigint`)
cannot all be made allocator-fallible, so the managed result is checked before
publication and this boundary will be documented.

Existing standard-library file, HTTP, socket, and scoped-process operations
keep their bounded or streaming defaults. Their host buffers are not charged
again to the managed heap; copying a completed result into `String` or `Bytes`
starts managed ownership and is charged exactly once.

## Implemented slice

The VM now maintains an O(1) logical managed-byte total and reconciles it from
live objects at collection boundaries. Ordinary object publication charges one
`HeapObject`; payload spans, strings, bytes, channel queues, and big integers
add their one owner-relative variable charge. Nursery promotion deliberately
does not increment the total. Channel enqueue/dequeue adjusts only the queue's
logical `Value` charge. The old slot override has been replaced by the positive
decimal `SOLVEIG_MANAGED_HEAP_LIMIT_BYTES`, with a 256 MiB default.

All production string, byte, and big-integer publication paths now pass through
checked interpreter helpers. A single value or aggregate payload larger than
the entire budget raises structured `HeapExhausted` before publishing its heap
object; byte and big-integer side-store reservation uses Rust's fallible
capacity API. The instruction and IO loops retain the existing recovery path:
when total logical ownership crosses the budget, they perform a full collection
and recheck the retained live set before defecting.

Decision #182 records the three ownership domains and supersedes the ambiguous
slot-limit vocabulary. ARCHITECTURE, TYPE_REGISTRY, VM/error/capacity docs, the
Prelude defect comment, and the ray-tracer capacity explanation now use the
implemented byte semantics. No dependency, timer, scheduler, global generator,
or second resource-accounting subsystem was added.

Focused evidence is green: the VM tests reject oversized byte and aggregate
payloads before publication, count mixed variable-size values exactly once,
and preserve the same logical byte total across nursery promotion. The
comprehensive language regression catches `HeapExhausted` under a 256 KiB
managed budget. The changed Prelude source is byte-identical after a Solveig
formatter stdin round-trip; `git diff --check` passes and no `.snap.new` file
exists. Benchmarks were not run because no performance claim is made.

The fingerprint-bound authoritative result is
`plan_v3/evidence/HARDEN-005.toml`, produced by the complete `vm-runtime`
profile: normal VM tests, the release bytecode verifier, VM GC stress, the full
repository suite, Rust formatting, strict repository-wide Clippy, and
`git diff --check`. Exact closeout: run `cargo xtask agent verify`, then
`cargo xtask agent finish` without editing the verified tree.
