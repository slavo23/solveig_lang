# HARDEN-006 — Responsive cancellable LSP checks

## Outcome

Workspace compilation cannot block the LSP protocol loop, obsolete checks stop
consuming useful work, and only the latest revision publishes diagnostics.

## Scope

- Move synchronous compilation off the current-thread async runtime.
- Add revision-aware cancellation points between compiler phases.
- Preserve immutable artifact reuse and bounded retained state.
- Test request latency during slow checks and burst edits.

## Acceptance criteria

- [ ] Hover or a lightweight request remains responsive during a slow check.
- [ ] Aborted revisions cannot publish diagnostics.
- [ ] Repeated edits do not accumulate compiler workers or retained snapshots.
- [ ] The existing 1,000-edit endurance property remains green.
- [ ] The `lsp-retained` profile passes.
