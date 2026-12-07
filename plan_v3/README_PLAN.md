# Solveig Plan — historical file-set guide (v4, 2026-07-30)

> **Superseded.** See [`README.md`](README.md) for the operational control plane
> and run `cargo xtask agent start` to resume work. The inventory below explains
> the earlier phase-plan layout only.

Drop this directory in place of the existing `plan_v3/`, then start the
executing LLM with the contents of `STARTER_PROMPT.md`.

**State**: Phases 0, A, B, C, D, G, M complete; H complete through H21 (CST
foundation + working LSP). Work resumes at **R1**.

**Phase order**: `G ✅ → M ✅ → H(≤H21) ✅ → R → S → T → I → N → P → J → L → O`
Cancelled: E (native backend), F (superseded by H), K (parallelism), register
machine, ANF.

Reading order for humans:

1. STARTER_PROMPT.md         — what the LLM is told; also the process summary
2. PLAN_OVERVIEW.md          — v4 constitution: decisions 1–35, invariants
                               I1–I14, phase gates
3. ARCHITECTURE.md           — layer responsibilities, dependency rules, the
                               anti-dumpster test, one position-resolution path
4. SOLVEIG_REVIEW_3.md       — the review motivating Phase R (8 findings)
5. PHASE_R_REPAIR.md         — inference, CST structure, IDE architecture (gate)
6. PHASE_S_PACKAGES.md       — packages, prelude as a library, stdlib
7. PHASE_T_FORMATTER.md      — solveig fmt with hard round-trip gates
8. PHASE_I_VM_CORE.md        — continuations, Runtime/Process, generational GC
9. PHASE_N_REPL.md           — interruptible REPL
10. PHASE_P_IO_ERRORS.md     — bifunctor IO, three error channels
11. PHASE_J_CONCURRENCY.md   — channels, interruption, sockets, downloader
12. PHASE_L_IO_DEPTH.md      — handles, bytes, environment, time
13. PHASE_O_PERFORMANCE.md   — benchmarks, dictionary specialization, dispatch
14. LIBRARIES.md             — approved dependencies and what they replace
15. CODE_GUIDE.md            — binding Rust rules, strict clippy, ice! macro
16. TYPE_REGISTRY.md         — blessed type per concept per stage
17. THEORY.md                — the references each piece must follow
18. EDITOR_SUPPORT.md        — editor tooling strategy
19. PARALLELISM_NOTE.md      — why K was cancelled, how to add it later
20. PROGRESS.md              — tracker, 108 session entries; keep it updated
21. DECISIONS.md             — append-only, 85 entries (#57–#65 are v4)
22. SOLVEIG_REVIEW_2.md      — the earlier review (v2/v3 rationale)

`historical/` holds completed and superseded phase files and prior versions of
the overview, starter prompt and code guide. Reference only — never execute.
