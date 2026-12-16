# ADR-0182 — Managed resource accounting uses logical live bytes

Date: 2026-12-16  
Status: accepted  
Task: HARDEN-005

## Context

The VM's historical `SOLVEIG_HEAP_LIMIT` counted uniform `HeapObject` slots.
Strings, immutable bytes, closure and constructor fields, channel queues, and
big integers keep their variable-size contents in heap-owned side stores. A
single object could therefore retain an arbitrarily large payload while being
charged as one slot. Counting physical backing-vector capacity instead would
make collection and allocator growth policy part of the public limit and would
double-count temporary nursery-to-old promotion copies.

The runtime also owns resources outside the managed heap. Process stacks and
scheduler tables already have a deterministic admission budget. IO workers,
buffers, handles, sockets, and child processes have different lifetimes and
recovery boundaries; pretending they are heap bytes would obscure rather than
strengthen their existing bounds and cleanup protocols.

## Decision

Replace the slot ceiling with `SOLVEIG_MANAGED_HEAP_LIMIT_BYTES`, defaulting to
256 MiB. The budget counts the logical bytes owned by every live heap object:
one `HeapObject`, plus exactly one charge for its payload values, string or byte
contents, channel queue values, or big-integer value and magnitude. Promotion
transfers ownership without increasing the charge. Spare vector capacity and
temporary collector copies are implementation storage rather than additional
logical owners.

The heap maintains this total incrementally and reconciles it from live
objects after collection. Crossing the total budget triggers a full collection
before `HeapExhausted` is raised. A single variable-size managed value larger
than the entire budget is rejected before its heap object is published, and
side-store reservation is fallible where Rust exposes `try_reserve`.

Keep three explicit resource domains. Managed values use the managed-heap byte
budget. Process tables, queues, and execution-vector capacities use the
scheduler budget from Decision #181. Host requests retain ownership of IO
buffers, handles, tasks, sockets, and child processes until their bounded read,
stream, cancellation, or scoped-cleanup protocol completes. Copying a host
result into `String` or `Bytes` transfers it into managed ownership and charges
that managed copy once. Third-party arithmetic intermediates and allocator
backing capacity are not claimed as deterministic managed bytes.

## Consequences

One enormous string, byte sequence, aggregate payload, channel queue, or big
integer can no longer evade the documented budget merely by occupying one
object slot. The units and environment name now describe the enforced
contract, and retained garbage gets one recovery collection before exhaustion
becomes observable. Promotion and separate physical side stores do not inflate
the logical total.

This is deterministic logical accounting, not an operating-system RSS promise.
Rust allocation can still fail while creating third-party or temporary host
values for which no fallible API exists. Host resources remain governed by
their operation-specific bounds and structured lifecycles rather than a false
unified byte estimate. The old `SOLVEIG_HEAP_LIMIT` override is superseded and
is no longer read.
