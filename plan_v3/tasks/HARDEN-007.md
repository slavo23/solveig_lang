# HARDEN-007 — Adversarial validation and fuzzing

## Outcome

CI continuously exercises malformed source, verified bytecode, scheduler state,
cancellation, and GC interactions beyond hand-selected valid programs.

## Scope

- Expand parser fuzzing to arbitrary UTF-8/bytes and depth boundaries.
- Add malformed and structure-aware bytecode fuzzing at the verifier boundary.
- Add scheduler/channel/timer/interruption state-model tests.
- Add GC/IO cancellation interaction stress.
- Integrate advisory scanning and appropriate sanitizer/Miri jobs where
  supported.

## Acceptance criteria

- [ ] Every hardened boundary has a time-bounded adversarial target.
- [ ] Fuzz corpora are deterministic and useful without public networking.
- [ ] CI commands and expected scheduling are documented.
- [ ] Any unsupported sanitizer/platform combination is explicit.
- [ ] The `compiler` profile passes after focused campaigns.
