# HARDEN-008 — Production-readiness audit

## Outcome

Re-audit the complete compiler, VM, host runtime, IDE, dependencies, and
operational documentation after HARDEN-001 through HARDEN-007, closing every
finding or recording an explicit supported boundary.

## Scope

- Repeat source, panic/unsafe, liveness, resource, and dependency audits.
- Re-run adversarial reproducers and full validation.
- Review public documentation against actual guarantees.
- Produce a concise residual-risk and release-readiness report.

## Acceptance criteria

- [ ] Original audit reproducers are fixed and permanently tested.
- [ ] Every unsafe block has a reviewed, mechanically protected invariant.
- [ ] Shutdown and resource guarantees are documented and tested.
- [ ] Dependency advisories and fuzz campaigns have current evidence.
- [ ] No stale snapshots or planning contradictions remain.
- [ ] The `release-hardening` profile passes.
