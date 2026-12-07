# Solveig agent protocol

This repository uses a version-controlled task state machine. Do not infer the
current task from chat history, `plan_v3/PROGRESS.md`, or unchecked phase lists.

## Start or resume work

1. Run `cargo xtask agent start` from the repository root.
2. Read the active task packet, checkpoint, and every context document printed
   by that command before editing.
3. Inspect `git status` and the existing diff. Preserve all user changes and
   completed work, including changes from an earlier uncommitted task.
4. Work only on the active task's outcome and acceptance criteria. Record an
   unrelated discovery in its checkpoint; do not fix it opportunistically.
5. Continue without asking for confirmation when the task has `autonomous`
   authority and no applicable owner gate.

If no task is active, `agent start` claims the highest-priority approved task
whose dependencies are complete. A `proposed` task is not approved work.

## Authority boundary

Read `plan_v3/AUTHORITY.md`. Ask the owner only for an explicit owner gate or
when completion requires language semantics, public API policy, a production
dependency, destructive action, or scope expansion not authorized by the task.
Do not ask routine preference or continuation questions when a safe in-scope
choice is available.

## Implementation rules

- `plan_v3/ARCHITECTURE.md` owns crate placement and dependency direction.
- `plan_v3/CODE_GUIDE.md` owns Rust style and invariant conventions.
- Consult `plan_v3/TYPE_REGISTRY.md` before adding a compiler/runtime stored
  type and update it in the same task when required.
- Consult `plan_v3/LIBRARIES.md` before adding a dependency. Production
  dependencies require an owner decision unless the active task already grants
  it.
- Use `plan_v3/THEORY.md` for algorithmic work and cite the governing reference
  in code where the existing guide requires it.
- User input must produce a diagnostic or structured runtime error, never a
  panic or undefined behavior. Internal invariants use `ice!`.
- Do not add duplicate algorithms, global mutable state, or upward/sibling
  dependencies.
- Preserve existing tests. Never weaken or delete a test to obtain a pass.
- Do not commit unless the owner explicitly requests it.

## Checkpoints and completion

Update the active task's checkpoint after each coherent slice, before a long
validation run, and whenever work stops. It must state the last safe result,
changed files, evidence, remaining work, and the exact next action.

When every acceptance criterion is satisfied:

1. Run `cargo xtask agent verify`; it executes the task's declared validation
   profile and records evidence against the current workspace fingerprint.
2. Fix failures without weakening the gate, then rerun verification.
3. Run `cargo xtask agent finish`. It refuses stale evidence, completes the
   task, and activates the next approved dependency-ready task.
4. Report the result, important limitations, and the newly active task.

Use `cargo xtask agent doctor` whenever planning state appears inconsistent.
`plan_v3/state.toml` is the sole editable source of task status;
`plan_v3/CURRENT.md` is generated from it.

## Validation invariants

The task profile is authoritative. At minimum, completion always includes Rust
formatting, strict Clippy, `git diff --check`, and a check for `.snap.new`
files. Runtime/heap/lowering changes require VM GC stress. Retained IDE or LSP
state changes require the endurance gate. Benchmarks run only for performance
claims.
