# Current Solveig work

> Generated from `plan_v3/state.toml`; do not edit by hand.

## Active task

**HARDEN-001 — Verified bytecode execution boundary**

- Status: `active`
- Authority: `autonomous`
- Validation profile: `vm-runtime`
- Task packet: [`plan_v3/tasks/HARDEN-001.md`](tasks/HARDEN-001.md)
- Checkpoint: [`plan_v3/checkpoints/HARDEN-001.md`](checkpoints/HARDEN-001.md)

### Required context

- `plan_v3/ARCHITECTURE.md#crate-responsibilities`
- `plan_v3/CODE_GUIDE.md#unsafe-rust`
- `plan_v3/TYPE_REGISTRY.md`
- `plan_v3/THEORY.md`
- `plan_v3/decisions/ADR-0177-agent-workflow.md`

### Owner gates

None. Proceed without asking for additional approval.

Run `cargo xtask agent status` to inspect the worktree and `cargo xtask agent verify` only after every acceptance criterion is satisfied.

Last completed task: `WORKFLOW-001`.
