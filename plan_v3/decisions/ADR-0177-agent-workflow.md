# ADR-0177 — Version-controlled executable agent workflow

Date: 2026-12-03  
Status: accepted  
Task: WORKFLOW-001

## Context

The project retained excellent implementation history, but startup required an
agent to read more than 20,000 planning lines. `STARTER_PROMPT.md` still selected
R5b while the end of `PROGRESS.md` reported every active phase complete. Current
state, historical narrative, policy, and evidence were mixed in two monolithic
append-only files.

The owner approved a workflow in which a fresh Codex session proceeds without
additional orientation unless an explicit owner decision is required.

## Decision

Use root `AGENTS.md` as a concise boot protocol and `plan_v3/state.toml` as the
sole task-status authority. `tools/xtask` validates the graph, resumes or claims
one approved task, generates `CURRENT.md`, executes named validation profiles,
records fingerprinted evidence, refuses stale completion, and activates the
next dependency-ready task.

Tasks distinguish `proposed` from owner-approved `ready` work and declare
authority plus explicit owner gates. Durable task packets and atomic checkpoints
replace session narratives. New decisions use individual ADRs; Decisions
#1–#176 and the old progress log remain immutable historical records.

## Consequences

Fresh sessions read bounded task-specific context instead of rediscovering
state. Planning contradictions become executable failures. Workflow state and
evidence are reviewable in Git. The mechanism adds repository-only serde/toml
use to `xtask`, reusing existing workspace dependencies; no production crate,
language representation, runtime behavior, or public API changes.
