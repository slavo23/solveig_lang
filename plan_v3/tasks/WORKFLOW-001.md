# WORKFLOW-001 — Version-controlled agent workflow

## Outcome

A fresh Codex session can discover, resume, validate, and advance approved
Solveig work from repository state without owner orientation or a copied starter
prompt.

## Scope

- Add concise root `AGENTS.md` boot instructions.
- Establish one machine-readable task graph and generated current-status page.
- Add explicit authority, checkpoint, validation, evidence, and completion
  contracts.
- Extend repository-only `xtask` with `agent start`, `status`, `doctor`,
  `verify`, and `finish`.
- Seed the owner-approved hardening roadmap from the completed safety audit.
- Freeze rather than delete the existing progress and decision history.

## Non-goals

- No compiler, language, standard-library, VM, or LSP behavior changes.
- No commits, hosted issue tracker, vector database, or external service.
- No automatic promotion of proposed work or bypass of an owner gate.

## Acceptance criteria

- [x] One tracked state file owns all task statuses and dependencies.
- [x] `CURRENT.md` is generated deterministically from that state.
- [x] Exactly one active/verifying task is enforced.
- [x] Dependency cycles, missing context, stale current state, missing profiles,
      duplicate IDs, and missing completion evidence are rejected.
- [x] Verification evidence is tied to a workspace fingerprint.
- [x] Finishing refuses missing, failed, or stale evidence.
- [x] Finishing activates the next approved dependency-ready task.
- [x] The existing test-tier CLI remains behaviorally compatible.
- [x] Historical planning records remain available but cease selecting work.
- [x] HARDEN-001 through HARDEN-008 are approved and dependency ordered.

## Architecture

`tools/xtask` owns repository workflow orchestration. It has no production
dependents and contains no compiler or language behavior. Planning data remains
under `plan_v3/`.

## Completion

Run the `workflow` validation profile through `cargo xtask agent verify`, then
`cargo xtask agent finish`. No registry or production-library update is needed.
