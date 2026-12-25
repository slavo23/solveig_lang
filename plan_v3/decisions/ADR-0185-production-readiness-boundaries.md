# ADR-0185 — Production-readiness ownership and residual boundaries

Status: accepted

Date: 2026-12-24

Task: HARDEN-008

## Context

The post-hardening audit found no executable `unsafe` and confirmed the
bytecode, GC, scheduler, compiler-cancellation, process-reaping, and typed host
error boundaries. It did find three retained-state and dependency gaps:

- files, HTTP bodies, sockets, uploads, and scoped children were closed, but
  append-only identity vectors retained one vacant slot per historical resource
  and closed handles retained path labels;
- a cancelled file or HTTP acquisition could finish after its language owner
  disappeared and remain open until runtime shutdown;
- LSP compilation sessions retained symbols from superseded edits, while the
  independent fuzz lockfile and production lockfile had drifted below current
  RustSec-patched dependency floors.

## Decision

Use monotonic 64-bit `HandleId`, `SocketId`, and `ChildProcessId` values as
opaque identities, separate from live-only ordered maps. Close removes the
host object, route, and descriptive metadata. Identities are never reused, so a
stale value is a controlled miss rather than an alias for a later resource.
Request slots record opening and closing handle transitions. If cancellation
wins an acquisition race, the scheduler closes the unclaimed worker resource
before removing its route. Identity-space exhaustion is reported as a
controlled runtime or IO error.

Keep incremental LSP compilation, but rebuild one workspace after exceeding
32,768 interned symbols and reapply its current overlays. This bounds identifiers
retained only by superseded edits without moving compilation onto the protocol
thread or adding another cache. A currently active project may itself exceed
the threshold; it remains valid and is rebuilt again before the following
check.

Keep both Cargo lockfiles advisory-clean. The production manifests declare the
patched direct floors for Rustls, Tokio, and URL. Pull-request advisory scanning
checks both the production and independent fuzz graphs with warnings denied.
No global generator, scheduler, timer, allocator, or toolchain installation is
introduced.

## Supported residual boundaries

- Owned terminal, filesystem, resolver, entropy, and HTTP calls without a
  portable cancellation primitive may outlive runtime teardown on detached
  workers. They own no VM reference or caller borrow. Strict and scoped child
  processes, sockets, TLS, and uploads retain explicit close/join/reap paths.
- Process cleanup owns the direct child. Descendant processes that deliberately
  escape that ownership are outside the guarantee.
- Host RSS is not one deterministic budget: managed heap and scheduler storage
  have logical admission limits, while third-party arithmetic intermediates,
  thread stacks, TLS, and host-library allocation remain host-owned.
- Compiler cancellation is cooperative at invariant-safe phase and module
  boundaries. One operation inside a module may run to the next boundary.
- Stable deterministic tests run on every supported developer platform.
  LibFuzzer, AddressSanitizer, and Miri remain scheduled Linux/nightly evidence;
  host IO is outside the Miri claim.

## Consequences

Retained host metadata is proportional to live resources rather than lifetime
churn, stale identities remain safe, and cancelled acquisition cannot defer a
file or HTTP body until VM shutdown. LSP memory no longer grows indefinitely
from unique names typed and then removed. Dependency evidence covers the same
two lockfiles used by production and fuzzing. The residual boundaries above are
explicit release constraints rather than implicit guarantees.
