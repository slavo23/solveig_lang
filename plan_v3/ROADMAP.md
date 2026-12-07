# Approved hardening roadmap

The repository safety audit identified eight ordered milestones. Their machine
state and dependencies live in [`state.toml`](state.toml); this page explains
the intended outcomes.

1. **HARDEN-001 — Verified bytecode execution boundary.** Remove undefined
   behavior reachable through unverified bytecode and make the execution trust
   boundary explicit.
2. **HARDEN-002 — Compiler nesting protection.** Turn adversarially deep source
   into bounded diagnostics rather than native stack overflow.
3. **HARDEN-003 — Guaranteed IO shutdown.** Ensure normal completion,
   interruption, and timeout cannot wait forever on abandoned blocking work.
4. **HARDEN-004 — Process lifecycle reclamation.** Reclaim completed green
   threads and bound scheduler/process memory.
5. **HARDEN-005 — Total runtime resource accounting.** Account for meaningful
   bytes and host resources, not only managed-heap object slots.
6. **HARDEN-006 — Responsive cancellable LSP checks.** Keep protocol handling
   responsive and prevent stale compilation publication.
7. **HARDEN-007 — Adversarial validation and fuzzing.** Expand malformed-source,
   bytecode, scheduler, cancellation, and GC coverage.
8. **HARDEN-008 — Production-readiness audit.** Re-run the safety audit and
   close or explicitly document every remaining boundary.

The tasks are owner-approved as `ready`, but dependencies keep exactly one
eligible at a time. Completing a task automatically activates the next one.
