# HARDEN-003 — Guaranteed IO cancellation and shutdown

## Outcome

Normal main completion, timeout, and interruption have bounded teardown and do
not hang behind abandoned blocking host operations.

## Scope

- Specify cancellation and shutdown behavior for every IO request family.
- Shut down structured siblings on normal main completion.
- Prevent terminal input from monopolizing ordered terminal output or scoped
  runtime teardown.
- Audit blocking DNS and filesystem work under the same contract.
- Add never-returning-input and worker-starvation regressions.

## Acceptance criteria

- [x] A child blocked in `readLine` cannot keep a completed main alive.
- [x] Cancelling input cannot poison subsequent terminal output.
- [x] Every IO request documents whether it is cancellable, bounded, or safely
      isolated.
- [x] Process and socket cleanup guarantees remain intact.
- [x] The `vm-runtime` profile passes.
