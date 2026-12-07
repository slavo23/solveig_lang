# WORKFLOW-001 checkpoint

## Last safe state

The executable control plane is implemented. Root instructions, authoritative
task state, generated current status, authority policy, validation profiles,
fingerprinted evidence, task packets, checkpoints, ADRs, and the complete
hardening graph are present. `plan_v3/` is explicitly re-included in Git.

## Current evidence

- The old starter prompt selects obsolete R5b work.
- The historical progress and decision logs exceed 14,000 lines together.
- `tools/xtask` is already the architecture-approved repository orchestrator.
- Official Codex guidance confirms root and nested `AGENTS.md` instructions are
  loaded at session start, with concise layered guidance preferred.
- `cargo test -p xtask` passes six state/graph/evidence tests.
- Focused strict Clippy for `xtask` passes.
- `cargo xtask agent doctor` reports consistent state and no `.snap.new` files.

## Exact next action

Run `cargo xtask agent verify`. If the complete profile passes, run
`cargo xtask agent finish`; it must mark WORKFLOW-001 complete and activate
HARDEN-001 without manual state editing.

## Do not redo

- Repository safety audit.
- Workflow architecture discussion.
- Hardening milestone selection.
