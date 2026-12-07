# Solveig engineering control plane

This directory contains Solveig's version-controlled architecture, approved
task graph, execution checkpoints, decisions, and validation evidence.

Start every implementation session with:

```sh
cargo xtask agent start
```

The command reads [`state.toml`](state.toml), checks the workflow, resumes or
claims one approved task, and prints its bounded context. The generated
[`CURRENT.md`](CURRENT.md) is the human-readable status page.

## Operational files

- [`state.toml`](state.toml) — sole source of truth for task status,
  dependencies, authority, and validation profiles.
- [`CURRENT.md`](CURRENT.md) — generated active-task summary; never edit it
  directly.
- [`ROADMAP.md`](ROADMAP.md) — human explanation of the approved task graph.
- [`AUTHORITY.md`](AUTHORITY.md) — decisions an agent may make and the owner
  gates that require a question.
- [`validation.toml`](validation.toml) — executable validation profiles.
- [`tasks/`](tasks/) — one durable packet and resumable checkpoint per task.
- [`decisions/`](decisions/) — one ADR per new decision, with an index.
- [`evidence/`](evidence/) — validation certificates written by `xtask`.

## Durable design references

[`ARCHITECTURE.md`](ARCHITECTURE.md), [`CODE_GUIDE.md`](CODE_GUIDE.md),
[`TYPE_REGISTRY.md`](TYPE_REGISTRY.md), [`LIBRARIES.md`](LIBRARIES.md), and
[`THEORY.md`](THEORY.md) remain authoritative. A task packet names only the
parts relevant to that task.

## Historical records

[`PROGRESS.md`](PROGRESS.md), [`DECISIONS.md`](DECISIONS.md), phase plans,
reviews, and [`historical/`](historical/) preserve the development record but
do not select current work. Decisions after #176 use individual ADR files.

Run `cargo xtask agent doctor` to detect conflicting task state, stale generated
status, missing context, broken dependencies, or absent completion evidence.
