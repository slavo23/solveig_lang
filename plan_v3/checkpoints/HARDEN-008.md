# HARDEN-008 checkpoint

The production-readiness implementation, documentation audit, and acceptance
work are complete. The fingerprint-bound `release-hardening` evidence is the
authoritative final result.

Safe result:

- The compiler, VM, host runtime, IDE, workflow, architecture, registries,
  dependency graphs, and HARDEN-001 through HARDEN-007 evidence were re-audited.
  The Rust production tree has no executable `unsafe`, unchecked access,
  transmute, or mutable static. Stale coding-guide and benchmark descriptions of
  a historical unchecked heap fetch are corrected.
- `HandleId`, `SocketId`, and `ChildProcessId` are monotonic `u64` identities
  separated from live-only `BTreeMap` storage. Close releases handle routes,
  paths, socket entries, uploads, and child metadata without allowing stale-id
  aliasing. Request slots now track opening/closing transitions, and cancelled
  file or HTTP acquisition closes an unclaimed worker resource immediately.
- Regressions cover repeated handle, route, and socket churn, stale identities,
  late cancelled acquisition, failed acquisition rollback, and scoped-child
  removal. Focused VM tests pass: 78 active tests and one child fixture ignored;
  the three new request-lifecycle tests also pass independently.
- LSP workspaces rebuild after exceeding 32,768 interned symbols and reapply
  current overlays. The focused overlay/rebuild regression passes. This closes
  superseded-edit symbol growth while preserving Decision #183's one-lane,
  latest-revision behavior.
- Production dependency floors are Rustls 0.23.46, Tokio 1.53.3, and URL 2.5.9.
  Both lockfiles carry the related transitive patches. The 2026-12-24 RustSec
  database at `33414a2a2e25a68505e69d6961660fe410126d90` reports no advisory in
  either the 260-package production graph or 161-package fuzz graph. CI now
  audits both lockfiles; the independent fuzz graph no longer retains its stale
  advisory/yanked selections.
- Decision #185, ARCHITECTURE, TYPE_REGISTRY, LIBRARIES, HTTP design, VM/IO/
  concurrency/LSP/testing docs, and the release-readiness report describe the
  implementation and supported residual boundaries. No new dependency,
  scheduler, timer, global generator, or mutable global state was introduced.
- The dedicated adversarial tier passes all four deterministic fuzz-corpus
  tests and all three VM state models normally and under GC stress. Formatting,
  strict workspace Clippy, `git diff --check`, and stale-snapshot rejection are
  included in the authoritative profile; no benchmark was run because this
  audit makes no performance claim.

Supported boundaries are recorded in ADR-0185 and
`docs/release-readiness.md`: safely detached owned host calls without portable
cancellation, direct-child process ownership, separate host RSS, cooperative
compiler cancellation, oversized active LSP projects, and scheduled
Linux/nightly fuzz/ASan/Miri evidence.

Exact next action: run `cargo xtask agent finish` once the successful evidence
is current. The workflow will report whether another dependency-ready task is
available or owner selection is required.
