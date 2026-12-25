# Release readiness

This report records the HARDEN-008 audit completed on 2026-12-24. Solveig is
ready for a source-built, non-production preview release within the supported
boundaries below. The audit found no known correctness or security blocker in
the repository-owned compiler and runtime paths; it is not a claim that a young
language implementation is defect-free.

## Audited guarantees

- Public bytecode execution verifies structure before the VM receives an
  execution capability. Malformed verifier input is never executed.
- The Rust production tree contains no `unsafe`, unchecked access, transmute,
  or mutable static. Production panics are centralized as compiler/runtime
  invariant failures; user, source, IO, and capacity failures use diagnostics,
  typed errors, or catchable defects.
- Recursive source syntax is rejected at the parser-owned nesting boundary.
  The managed heap, live process count, and accounted scheduler storage have
  deterministic admission limits and recovery tests.
- Main completion interrupts and drains sibling Solveig processes. Strict and
  scoped direct children are terminated, reaped, and joined. Sockets, TLS,
  uploads, files, HTTP bodies, and scoped children have explicit lifecycle
  owners.
- Host resource identities are monotonic and never alias. Their maps retain
  live entries only; close releases routes, path labels, and per-resource state.
  A cancelled acquisition that finishes late is closed as unclaimed.
- LSP compilation runs in one cancellable worker lane, serves reads from the
  last completed snapshot, publishes only the current revision, and rebuilds a
  workspace after it exceeds 32,768 interned symbols to release superseded
  identifiers.

The original HARDEN-001 through HARDEN-007 reproducers remain permanent tests:
verified bytecode, recursive parser depth, blocked host IO, process reclamation,
managed resource exhaustion, cancellable LSP revisions, deterministic fuzz
corpora, scheduler models, and GC-stressed IO cancellation.

## Dependency and adversarial evidence

Both `Cargo.lock` and `fuzz/Cargo.lock` were checked against the RustSec
advisory database at commit `33414a2a2e25a68505e69d6961660fe410126d90`
(2026-12-24). The audit covers 260 production and 161 fuzz-graph packages with
no known advisory. Direct security floors are Rustls 0.23.46, Tokio 1.53.3,
and URL 2.5.9; related transitive patches are locked in both graphs where
applicable. CI scans both lockfiles with warnings denied.

The stable adversarial tier replays all committed parser and bytecode corpora,
verifier categories, scheduler models, and GC-stressed cancellation. The most
recent bounded libFuzzer campaign is HARDEN-007's 2026-12-23 evidence. Weekly
Linux jobs refresh all four fuzz targets, VM AddressSanitizer models, and pure
syntax Miri coverage.

The authoritative command evidence is stored in
`plan_v3/evidence/HARDEN-008.toml`. It includes the complete repository gate,
stress tier, Rust formatting, all-target/all-feature Clippy with warnings
denied, and whitespace validation. No benchmark was run because the audit makes
no performance claim.

## Supported boundaries

- Some owned blocking host calls have no portable cancellation primitive.
  Runtime teardown may detach those workers; their data is owned and contains
  no VM reference or caller borrow. Process, socket, TLS, and upload resources
  use their stronger explicit cleanup paths.
- Process lifecycle guarantees cover the direct child. Descendants that
  deliberately escape that ownership are outside the contract.
- Managed heap and scheduler storage have logical budgets, not a promise about
  total resident memory. Host thread stacks, TLS, system libraries, and
  temporary third-party numeric allocations remain host-owned.
- Compiler cancellation is cooperative. A phase or one module operation runs
  until its next invariant-safe polling boundary.
- A single currently active LSP project may itself exceed 32,768 symbols. It
  remains supported, but subsequent revisions rebuild instead of retaining the
  oversized interner incrementally.
- Stable hermetic tests are the cross-platform baseline. Fuzzing, ASan, and
  Miri are scheduled Linux/nightly evidence and do not extend Miri's claim to
  host IO.

Release users should treat this as preview software, keep input and resource
limits enabled, and report a minimized source program or fixture for any crash,
hang, or incorrect result.
