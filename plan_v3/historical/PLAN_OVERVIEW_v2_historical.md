# Solveig Rebuild — Plan Overview (v2, 2026-07-28)

This file is the constitution for the project. Every other plan file defers to
it. Read it fully before doing anything. Re-read it at the start of every work
session.

**v2 note.** Phases 0, A, B, C and D are COMPLETE (see PROGRESS.md). The owner
has changed direction: **no machine-code backend**. Solveig targets one
excellent, general-purpose, concurrent virtual machine plus a production-quality
LSP. Phase E (ANF/Cranelift/GC/Perceus) is CANCELLED and replaced by Phases
G–L below. Nothing in the completed phases is invalidated; the new phases build
on them and repair specific drift found in the second review
(`SOLVEIG_REVIEW_2.md`, required reading before Phase G).

## What Solveig is becoming

A practical, bytecode-compiled, statically typed functional language with
higher-rank types and typeclasses, executed by a concurrent VM with green
threads, typed channels, exceptions, and a full IO surface — plus an LSP that
makes it pleasant to write. General purpose: CLI tools, data processing,
servers, scripts.

## Locked design decisions (do not re-litigate)

Decisions 1–11 are from v1 and remain binding except where struck. Decisions
12–20 are new in v2.

1. **Higher-rank polymorphism stays.** Bidirectional Dunfield–Krishnaswami
   checking with an ordered algorithmic context.
2. **Typeclasses are single-parameter** with superclasses.
3. **Operators are user-definable, Haskell style**, with fixity declarations
   and a separate fixity-resolution pass.
4. **IO is monadic.** `IO a` is an abstract compiler-known type constructor.
5. **Numeric/string scope**: `Int` = i64, `Float` = f64, `Char`, `String`
   (immutable UTF-8). No bignum.
6. **LSP-readiness is a first-class goal.** In v2 the LSP is actually built
   (Phase H). No incremental-computation framework (no salsa) — see 17.
7. ~~No mutable references/arrays.~~ **STRUCK in v2.** Concurrency primitives
   (channels) are mutable shared runtime objects. Mutation stays confined to
   IO-level primitives; the pure language remains immutable and user-facing
   mutable references are still out of scope unless separately approved.
8. **Typed holes (`??`) are load-bearing.** They become an LSP feature.
9. **Breaking `.sv` surface syntax is allowed** when examples, docs, and
   goldens are updated in the same task.
10. **The VM stays** — in v2 it is the *only* execution target and the primary
    engineering investment.
11. **Perceus is not in scope**, permanently. The VM uses tracing GC.
12. **No native-code backend.** Cranelift, LLVM, and any JIT are out of scope.
    No task may add code whose only purpose is to prepare for one.
13. **Concurrency model is GHC-style**, not BEAM-style: green threads (N:M) on
    a **shared heap**, values passed between threads by pointer, tracing GC
    over the whole heap. Not per-process heaps, not copying message passing.
14. **Concurrency surface is typed channels**, not actor mailboxes. There is no
    process-identity-addressed `send`. `Chan a` is the runtime primitive;
    `MVar`, semaphores and similar are prelude code on top of it.
15. **Structured concurrency, not OTP supervision.** Scoped combinators
    (`withThread`, `race`, `concurrently`, `timeout`). Erlang-style links,
    monitors and supervision trees are NOT runtime features.
16. **Exceptions, not `Result`, for IO errors** — following GHC. A closed
    `IOError` ADT (Solveig has no existential types, so no extensible
    hierarchy), `throwIO`/`catch`/`try`/`bracket`/`finally`, plus asynchronous
    delivery at safe points for cancellation.
17. **Parallelism is staged.** Phases I–J deliver a single-OS-thread scheduler
    with green threads and offloaded blocking IO. Phase K adds multiple
    capabilities for real CPU parallelism. Do not attempt K's work during I or
    J, and do not design I or J so as to foreclose K (see PHASE_I
    "Forward-compatibility rules").
18. **STM is out of scope.** Documented as possible future work.
19. **Foundation repair precedes new features.** Phase G completes before H, I,
    J, K or L begins. Explicit owner decision.
20. **CODE_GUIDE.md is binding** for all code from v2 onward, and Phase G
    retrofits existing code to it. TYPE_REGISTRY.md is updated whenever a type
    is added, removed or unified.

## Crate layout

The layout achieved in Phase A6 is correct and stays:

```
crates/
  solveig-base       Session, interner, Symbol, FileId, SourceMap, spans,
                     Diagnostic + DiagnosticSink. No ariadne.
  solveig-report     ariadne rendering (CLI backend).
  solveig-syntax     lexer, recovering parser, surface AST, fixity resolution.
  solveig-ast        core language, IDs and tables, pretty-printing.
  solveig-resolve    name resolution, module graph, module APIs.
  solveig-check      kind inference, bidirectional checker, evidence solver,
                     exhaustiveness, holes, core linter.
  solveig-lower      core -> IR -> closure IR, dictionary desugaring.
  solveig-vm         bytecode, runtime, scheduler, heap, builtins.
  solveig-driver     Compilation: orchestration, artifacts, library API.
  solveig            CLI binary (thin).
```

New in v2: `solveig-lsp` (tower-lsp server over solveig-driver, Phase H).
`solveig-codegen` and `solveig-rt` from v1 are cancelled and must not be
created.

## Global invariants — check before marking ANY task done

- **I1. Green suite.** `cargo test --workspace` passes; golden run output is
  byte-identical unless the task explicitly authorizes a change (recorded in
  DECISIONS.md).
- **I2. No panics on user input.** `panic!`/`unwrap`/`expect` only for internal
  invariants, message prefixed `ICE:` and stating the invariant. Anything a
  user can trigger — including at runtime — becomes a diagnostic, a
  `RuntimeError`, or a catchable exception.
- **I3. No stringly-typed identity.** Identity is `Symbol`/`DefId`/`TyConId`/
  `TyVarId`/etc. **After Phase G there is no global name registry**: names are
  reachable only through explicitly threaded state.
- **I4. Diagnostics are structured.** No pass calls ariadne or prints to
  stderr. The driver *returns* diagnostics; only the CLI renders them.
- **I5. Typed artifacts survive.** Per-module elaborated core with spans and
  types is retained by the driver.
- **I6. Format and lints.** `cargo fmt --check` and
  `cargo clippy --workspace --all-targets` clean at the levels configured in
  CODE_GUIDE.md §10.
- **I7. Core linter.** `--verify-core` runs in every test run.
- **I8. GC safety (new).** Every VM value that must survive an allocation point
  is reachable from the documented root set. Native code holding a `Value`
  across a potential allocation must root it. At least one suite job runs with
  `SOLVEIG_GC_STRESS=1`.
- **I9. Deterministic tests (new).** Concurrency tests must be deterministic:
  scheduler deterministic mode (fixed reduction budget, fixed run-queue order,
  seeded where applicable). No sleeps for synchronization, no wall-clock
  assertions.
- **I10. Type registry (new).** Adding, removing or unifying a compiler/VM type
  requires a matching TYPE_REGISTRY.md edit in the same commit.

## Working rules for the executing LLM

- **One task per session.** Tasks are `<PHASE><number>` (G3, I7). Do exactly
  one, fully, including tests, then update PROGRESS.md.
- **Read before writing.** Read the task spec, its Context pointers, and the
  actual source before editing.
- **Follow the code guide.** CODE_GUIDE.md is binding: naming, module shape,
  error/panic policy, ownership and smart-pointer policy, interior mutability,
  comment rules, the LLM-smell blacklist, clippy config, dependency policy.
  Audit your diff against §7, §8 and §9 before finishing.
- **Follow the theory.** THEORY.md names the paper or reference implementation
  for every algorithmic topic, including the runtime topics added in v2. Cite
  it in a comment at the implementing function. Do not invent algorithms.
- **Small, reviewable commits** within a task (`G3.1`, `G3.2`, …).
- **Never delete a test to make it pass.**
- **No drive-by refactors.** Log to PROGRESS.md Backlog instead.
- **When blocked or surprised, stop.** Write an OPEN QUESTION into
  DECISIONS.md, mark the task `[!]` in PROGRESS.md, ask the owner.
- **Behavior-preserving phases are exactly that.** Phases G and H, and tasks
  I1–I5, must not change observable program behavior; the golden suites define
  it.

## File map of this plan

- PLAN_OVERVIEW.md — this file.
- CODE_GUIDE.md — binding Rust style/quality rules. **New in v2.**
- TYPE_REGISTRY.md — blessed type per concept per stage. **New in v2.**
- THEORY.md — required references per topic (v2 adds runtime/LSP sections).
- PHASE_0/A/B/C/D — completed; historical reference.
- PHASE_E_BACKENDS.md — CANCELLED; kept for history, do not execute.
- PHASE_G_FOUNDATION_REPAIR.md — identity, diagnostics API, panics, dedupe.
- PHASE_H_DRIVER_LSP.md — driver API and the LSP server.
- PHASE_I_VM_CORE.md — trampolined IO, GC roots, Runtime/Process, scheduler.
- PHASE_J_CONCURRENCY.md — channels, exceptions, cancellation, combinators.
- PHASE_K_PARALLELISM.md — multiple capabilities, parallel-safe GC.
- PHASE_L_IO_DEPTH.md — handles, bytes, env/process, time, network.
- PROGRESS.md — the tracker; single source of truth for state.
- DECISIONS.md — append-only decision/deviation log.
- SOLVEIG_REVIEW_2.md — the review that motivated v2. Required before Phase G.
- solveig_architecture_review.md, PLAN_OVERVIEW_v1_historical.md — history.

## Phase order and gates

`G → H → I → J → K → L`.

G is a hard gate: nothing else starts until G's exit criteria hold. H and I are
independent of each other and may be swapped if the owner asks. J requires I.
K requires J. L may begin after J and may interleave with K only with owner
approval. Do not start a later phase's tasks early unless marked
`[parallel-ok]`.
