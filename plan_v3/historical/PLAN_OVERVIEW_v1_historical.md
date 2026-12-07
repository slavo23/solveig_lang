# Solveig Rebuild — Plan Overview

This file is the constitution for the rebuild. Every other plan file defers to it.
Read it fully before doing anything. Re-read it at the start of every work session.

## What Solveig is becoming

A practical, compiled, typed functional language. Current feature set is being
*stabilized and cleaned*, not expanded arbitrarily. Two backends: the existing
bytecode VM (kept, eventually REPL-focused) and a Cranelift AOT backend (new).
The architecture must be LSP-ready throughout.

## Locked design decisions (do not re-litigate)

These were decided by the project owner. Do not change them, "simplify" them
away, or implement alternatives, even if a change seems easier:

1. **Higher-rank polymorphism stays.** The checker remains bidirectional in the
   Dunfield–Krishnaswami style with an ordered algorithmic context. First-class
   `forall` in annotations is a feature.
2. **Typeclasses are single-parameter** with superclasses. The internal
   `Predicate` representation may keep `args: Vec<Type>`, but resolver and
   checker must reject classes/instances with ≠ 1 parameter with a proper
   diagnostic.
3. **Operators are user-definable, Haskell style**: symbolic operator names,
   fixity declarations (`infixl`/`infixr`/`infix` + precedence 0–9), fixity
   resolution as a separate pass over flat operator sequences. Builtin operators
   (`+`, `==`, `<`, ...) become ordinary prelude functions/class methods.
4. **IO is monadic.** `IO a` is an abstract compiler-known type constructor;
   `pureIO`/`bindIO` and primitives are builtins; `main : IO Unit`.
5. **Numeric/string scope**: `Int` = i64, `Float` = f64, `Char`, `String`
   (immutable UTF-8). No bignum for now.
6. **No incremental compilation machinery** (no salsa). LSP-readiness means:
   no panics on user input, accumulated structured diagnostics, FileId-based
   spans, per-module retained typed artifacts, driver usable as a library.
7. **No mutable references/arrays** for now.
8. **Typed holes (`??`) are load-bearing.** Preserve `HoleInfo` (span, expected
   type, context, suggestions) through the rewrite; it becomes an LSP feature.
9. **Breaking `.sv` surface syntax is allowed**, provided every example and
   test is updated in the same task and the golden suite is green afterward.
10. **The VM stays.** Never delete or degrade the VM to make another phase
    easier. Cranelift is additive.
11. **Perceus is NOT in scope.** Cranelift ships with a tracing GC first.
    Perceus is a documented future branch (see THEORY.md), nothing more.

## Target crate layout

```
crates/
  solveig-base       Session, interner (Symbol), FileId, SourceMap, spans,
                     Diagnostic + DiagnosticSink. NO ariadne dependency here.
  solveig-report     ariadne rendering of diagnostics (CLI backend only).
  solveig-syntax     lexer, recovering parser, surface AST, fixity resolution.
  solveig-ast        core language: Ty, Kind, Term, Pattern, declarations,
                     DefId/TyConId/CtorId/ClassId tables, pretty-printing.
  solveig-resolve    name resolution, module graph, module APIs, ResolveError.
  solveig-check      kind inference, bidirectional checker, constraint solver
                     WITH evidence, exhaustiveness, holes.
  solveig-lower      elaborated core → IR → ANF closure IR (incl. evidence →
                     dictionary desugaring).
  solveig-vm         bytecode + VM + heap + builtins runtime.
  solveig-codegen    Cranelift backend + GC runtime (Phase E).
  solveig-driver     Compilation: orchestration, per-module artifacts,
                     library API for CLI and LSP.
  solveig            CLI binary (thin).
  solveig-lsp        tower-lsp server over solveig-driver (Phase F).
```

Migration mapping from today's crates: `surface`→`solveig-syntax`,
`core`→`solveig-ast`, `syntax`→`solveig-check`, `lowering`→`solveig-lower`,
`runtime`→`solveig-vm`, `base`→`solveig-base`+`solveig-report`,
`src/resolver.rs`+parts of `src/project.rs`→`solveig-resolve`, rest of the root
crate → `solveig-driver` + `solveig`. Renames happen in Phase A; content moves
are specified per phase.

## Global invariants — check before marking ANY task done

- **I1. Green suite.** `cargo test --workspace` passes and the golden
  end-to-end suite (Phase 0) is byte-identical (or `.expected` files were
  intentionally updated in the same task, with the diff explained in
  DECISIONS.md).
- **I2. No new panics on user input.** `panic!`/`unwrap`/`expect` are permitted
  only for internal invariants ("ICE"), and every such site must state the
  invariant in the message: `panic!("ICE: <invariant>")`. User-triggerable
  failures go through the DiagnosticSink.
- **I3. No stringly-typed identity.** After Phase A, no new code may compare,
  concatenate, or split identifier strings for semantic purposes. Identity is
  `Symbol`/`DefId`/`TyConId`/etc.
- **I4. Diagnostics are structured.** No pass calls ariadne or `eprintln!` for
  user-facing errors. Everything goes through `Diagnostic` → sink.
- **I5. Typed artifacts survive.** The per-module elaborated, type-annotated
  core (with spans and inferred types on nodes) is retained by the driver and
  never destructively erased mid-pipeline.
- **I6. Warnings compile.** `cargo clippy --workspace` introduces no new
  warnings (fix or explicitly `#[allow]` with a one-line justification).
- **I7. Core linter.** From Phase C onward, `--verify-core` runs the core
  well-formedness linter after checking and after lowering in every test run.

## Working rules for the executing LLM

- **One task per session.** Tasks are identified as `<PHASE><number>` (A3, C7).
  Do exactly one task, fully, including its tests, then update PROGRESS.md.
- **Read before writing.** Before editing a file, read it. Before a task, read
  the task's phase file section AND the "Context" pointers it lists.
- **Small, reviewable diffs.** Prefer several small commits within a task
  ("A3.1 add Symbol type", "A3.2 thread through lexer") over one giant commit.
- **Never delete a test to make it pass.** If a test's expectation must change,
  the task must say so, or you must record the reason in DECISIONS.md and
  update the `.expected` file deliberately.
- **Follow the theory.** For anything algorithmic (subtyping, instantiation,
  evidence, fixity, exhaustiveness, ANF, GC), THEORY.md names the paper or
  reference implementation to follow. Implement what the reference says; if
  the existing code disagrees with the reference, the reference wins unless
  DECISIONS.md documents why not. Do not invent novel algorithms.
- **When blocked or surprised**: do not improvise a workaround that changes
  semantics. Write the problem into DECISIONS.md under "Open questions", mark
  the task `BLOCKED` in PROGRESS.md, and stop (ask the owner).
- **No drive-by refactors.** If you notice something ugly outside the current
  task, add it to PROGRESS.md under "Backlog", don't fix it now.
- **Keep behavior identical unless the task says otherwise.** Phases 0–B are
  behavior-preserving refactors; the golden suite is the definition of
  "behavior".

## File map of this plan

- PLAN_OVERVIEW.md — this file.
- PHASE_0_TEST_HARNESS.md … PHASE_F_LSP.md — ordered task lists.
- THEORY.md — required reading and references per topic.
- PROGRESS.md — the tracker. Update it every task. It is the single source of
  truth for "where are we".
- DECISIONS.md — append-only log of deviations, surprises, owner decisions.
- solveig_architecture_review.md — the review that motivated this plan;
  background reading, not a task list.

## Phase order and gates

Phases run strictly in order: 0 → A → B → C → D → E → F. A phase is "done" when
every task is checked in PROGRESS.md and the phase's exit criteria (end of each
phase file) hold. Do not start tasks from a later phase early, even trivial
ones, except tasks explicitly marked `[parallel-ok]`.
