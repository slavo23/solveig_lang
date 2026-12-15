# HARDEN-004 — Process lifecycle and scheduler memory reclamation

## Outcome

Completed green threads promptly release execution storage, identities remain
safe when slots are reused, and total scheduler growth is bounded.

## Scope

- Replace large eager process capacities with measured/lazy storage.
- Reclaim terminal stacks and continuations.
- Introduce safe slot reuse or an equivalent bounded lifecycle design.
- Add process-count and scheduler-memory limits with structured defects.
- Add spawn/finish memory regressions.

## Acceptance criteria

- [x] Ten thousand completed trivial threads do not retain proportional stack
      capacity.
- [x] Stale thread identities cannot address a reused process.
- [x] Resource exhaustion is deterministic and catchable at the documented
      boundary.
- [x] Existing scheduler fairness and structured-concurrency tests pass.
- [x] The `vm-runtime` profile passes.
