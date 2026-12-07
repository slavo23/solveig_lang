# Agent authority policy

The task graph separates approved implementation work from owner decisions.
An agent proceeds autonomously only within the active task's declared outcome,
non-goals, and acceptance criteria.

## Autonomous decisions

Unless a task says otherwise, an agent may choose:

- private implementation structure within the existing architecture;
- tests and fixtures needed to prove an acceptance criterion;
- behavior-preserving refactoring required by the task;
- structured diagnostics and internal invariant handling;
- dependency-free tooling and documentation updates required for completion;
- measured performance choices that preserve public semantics.

These decisions must still obey the code guide, registries, dependency policy,
and the active task's scope.

## Owner gates

The agent stops and asks one precise question before:

- choosing new language syntax or semantics;
- changing public API or error semantics outside an already approved design;
- adding a production dependency not authorized by the task;
- deleting supported behavior or user data;
- changing concurrency, cancellation, resource, or security policy when the
  task does not already specify the contract;
- expanding work into a separate milestone;
- promoting a `proposed` task to `ready`.

A task may list a narrower owner gate. If no listed gate applies and authority
is `autonomous`, the agent does not ask routine preference or continuation
questions.

## Blocked work

When a genuine owner gate or external blocker prevents progress:

1. Set the task to `blocked` in `state.toml`.
2. Record completed work and the exact next action in its checkpoint.
3. Add one concrete question and the consequences of each meaningful choice.
4. Use the workflow transition command to regenerate `CURRENT.md`.

Difficulty, long validation, or an implementation choice with a safe default
is not a blocker.
