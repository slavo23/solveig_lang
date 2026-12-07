# Solveig Plan — Overview (v5, 2026-08-01)

Constitution for the project. Everything else defers to it. Read fully before
doing anything; re-read at the start of every session.

> **Operational update (2026-12-03):** the locked language and architecture
> decisions in this document remain binding, but its phase status is historical.
> `plan_v3/state.toml` is the sole current-task authority. Root `AGENTS.md` and
> each active task packet route agents to the relevant parts of this
> constitution; a full reread is no longer required for unrelated work.

## Status

Phases 0, A, B, C, D and G are **complete** (see PROGRESS.md, 138 commits).
The compiler front end, typeclass evidence system, exhaustiveness checking,
language surface (operators, IO, do-notation, Show) and the Phase G foundation
repair are all done and covered by 36 golden run cases, 28 golden diagnostic
cases and 81 unit tests.

v3 revises the *remaining* plan after a design conversation with the owner. The
direction is unchanged in spirit — one excellent VM, excellent editor support —
but the ordering and the runtime design are simpler than v2 proposed.

## What Solveig is

A practical, bytecode-compiled, statically typed, **strict** functional
language with higher-rank types and single-parameter typeclasses. General
purpose: CLI tools, data processing, scrapers, small network programs,
interpreters. Executed by one VM with green threads. Edited with a
production-quality LSP.

Strictness is a deliberate advantage worth stating: Solveig has none of the
space leaks, `seq`/bang-pattern folklore, `foldl` vs `foldl'` traps, lazy IO or
imprecise-exception ordering problems that make lazy languages hairy.

## Locked design decisions

Decisions 1–20 are from v1/v2 and remain binding except where struck.
Decisions 21–30 are new or revised in v3.

1. **Higher-rank polymorphism stays.** Bidirectional DK checking with an
   ordered algorithmic context.
2. **Typeclasses are single-parameter** with superclasses.
3. **Operators are user-definable, Haskell style**, with fixity declarations
   and a separate fixity-resolution pass.
4. **IO is monadic.** Revised by decision 24 (bifunctor `IO e a`).
5. **Numeric/string scope**: `Int` = checked i64, `BigInt` = arbitrary-precision
   signed integer, `Float` = IEEE binary64, `Char`, `String` (immutable UTF-8).
   No arbitrary-precision floating type. Revised by owner-approved decision 171.
6. **LSP-readiness is a first-class goal**; in v3 the LSP is built early
   (Phase H). No incremental-computation framework (no salsa).
7. ~~No mutable references.~~ Struck: channels are mutable runtime objects.
   Mutation stays confined to IO primitives; user-facing mutable references
   remain out of scope.
8. **Typed holes (`??`) are load-bearing** and become an LSP feature.
9. **Breaking `.sv` syntax is allowed** when examples, docs and goldens are
   updated in the same task.
10. **The VM is the only execution target.**
11. **Perceus is out of scope, permanently.** Tracing GC.
12. **No native-code backend.** No Cranelift, no LLVM, no JIT. No task may add
    code whose only purpose is to prepare for one.
13. ~~GHC-style shared-heap parallelism.~~ **Struck.** See decision 25.
14. **Concurrency surface is typed channels**, not actor mailboxes.
15. **Structured concurrency, not OTP supervision.** `withThread`, `race`,
    `concurrently`, `timeout`. No links, monitors or supervision trees.
16. ~~GHC-style exceptions for IO errors.~~ **Revised by decision 24.**
17. ~~Staged parallelism.~~ **Struck.** See decision 25.
18. **STM is out of scope.**
19. **Foundation repair precedes features.** Satisfied: Phase G is done.
20. **CODE_GUIDE.md is binding; TYPE_REGISTRY.md is maintained** whenever a
    type is added, removed or unified.
21. **The parser produces a lossless CST** (hand-rolled, not rowan), from which
    an owned surface AST is lowered. The AST is not a view over the CST,
    because fixity resolution reshapes the tree. Every AST node carries a CST
    node id.
22. **One continuation stack inside the VM.** The interpreter never recurses
    into itself from Rust. Green threads, exceptions, cancellation, `timeout`
    and REPL interruption are all the same mechanism. Delimited continuations
    are *not* exposed to users, but the runtime must remain capable of them.
23. **Generational GC with a bump-allocated nursery and copying minor
    collections**, designed in from the start of Phase I rather than retrofitted.
    Immutability means write barriers are needed only on the few genuinely
    mutable operations (channel state, global thunk forcing).
24. **Bifunctor IO: `IO e a`.** Expected errors live in the type and
    short-circuit through `bind`. The primitive keeps the name `IO`; the
    prelude defines `type Task a = IO IOError a`. Built-in primitives use a
    closed `IOError` ADT; user code maps into its own error types explicitly.
    Three distinct channels, never blurred:
    - *typed errors* — in the signature, handled with `catchError`/`mapError`;
    - *defects* — division by zero, explicit `error`, exhaustion; unwind, only
      catchable at a scope boundary. (Incomplete matches are **not** here:
      TC0016 catches them at compile time.)
    - *interruption* — `killThread`, `timeout`, `race` losers; delivered at
      safe points; `bracket` must still release.
25. **Concurrency only. Parallelism is deliberately unspecified.** Green
    threads on one OS thread with blocking IO offloaded. Parallelism is a
    documented open question (PARALLELISM_NOTE.md) with three rules preserved
    so it stays addable: no VM state in statics; `Value`/`ObjId` are meaningful
    only alongside their own heap; `Runtime` owns everything shared.
26. **Blocking-style concurrency, not async/await.** No futures, no `Future`
    typeclass, no function colouring. A thread per connection that blocks is
    the idiom.
27. **Type aliases exist** (Haskell-style, fully applied only, expanded at
    resolve time). Required by decision 24.
28. **Surface-area discipline.** Every new construct must either replace an
    existing one or justify why the existing one cannot express it. The closed
    "no" list: no laziness, no records with field punning, no newtype/data
    distinction, no GADTs, no type families, no MPTCs, no async/await, no STM,
    no OTP supervision, no user-facing effect handlers, no macros. The
    executor may not add anything on this list; changing it is an owner
    decision recorded in DECISIONS.md.
29. **No tree-sitter grammar.** The CST plus LSP semantic tokens cover it. See
    EDITOR_SUPPORT.md §4 for the conditions under which this would be revisited.
30. **Acceptance programs drive scope.** A phase that claims a capability is
    not done until a real program using it lives in `examples/` and is
    golden-tested. The headline one is a concurrent downloader-and-processor
    (Phase J).

31. **ARCHITECTURE.md is binding.** One sentence of responsibility per crate,
    no upward or sibling dependencies, one position-resolution path, and the
    three-question anti-dumpster test before adding any module.
32. **LIBRARIES.md is binding** and replaces the old pre-approved dependency
    list. Prefer a maintained library over hand-rolled code for anything that is
    not Solveig-specific domain logic; write the domain logic yourself.
33. **No register machine, no ANF, no NaN-boxing.** The stack machine stays.
34. **No broad defaulting for ambiguous constraints.** Ambiguity remains an
    error except for the closed numeric-literal rule in decision 171:
    unconstrained whole literals choose `Int`, out-of-range whole literals
    choose `BigInt`, and a `Fractional` literal constraint chooses `Float`.
35. **The prelude is an implicitly-imported package, not a compiler special
    case** (Phase S). `std` is separate and importable, not automatic.
36. **Module visibility has three deliberate levels.** Declarations are
    package-internal by default; one centralized `export (...)` directive
    publishes names to dependency packages; one centralized `private (...)`
    directive restricts exceptional helpers to their defining module. Imports
    are qualified by default, unqualified scope is explicit, re-exports are
    explicit, and data representations are either opaque (`T`) or fully open
    (`T(..)`). See Phase V and decision #140.
37. **One strict resource and data vocabulary spans the standard library.**
    Incremental data uses a higher-rank scoped `Stream`, not lazy IO. Expected
    failures use typed domain errors, public operations are total by default,
    text and bytes remain distinct, and practical whole-input conveniences sit
    beside explicit bounded/streaming policy rather than requiring limits at
    every call. See Phase V and decision #141.

## Crate layout

See **ARCHITECTURE.md** for the authoritative layer stack, one-sentence
responsibilities and dependency rules. Summary:

```
crates/
  solveig-base       Session, Names, interner, Symbol, FileId, SourceMap,
                     spans, Diagnostic + sink, the ice! macro.
  solveig-package    manifests and package layout (Phase S).
  solveig-ide        editor features, protocol-agnostic (Phase R task R8).
  solveig-fmt        the formatter (Phase T).
  solveig-report     ariadne rendering (CLI backend only).
  solveig-syntax     lexer with trivia, event-emitting parser, CST, CST->AST
                     lowering, surface AST, fixity resolution.
  solveig-ast        core language, IDs and tables, pretty-printing.
  solveig-resolve    name resolution, module graph, module APIs.
  solveig-check      kind inference, bidirectional checker, evidence solver,
                     exhaustiveness, holes, core linter.
  solveig-lower      core -> IR -> closure IR, dictionary desugaring.
  solveig-vm         bytecode, runtime, processes, scheduler, heap, builtins.
  solveig-driver     Compilation: orchestration, artifacts, library API.
  solveig-lsp        tower-lsp server over solveig-driver (Phase H).
  tools/xtask        repository validation and agent-workflow orchestration.
```

The CLI binary is the **root package**, not `crates/solveig`: the repository
root `Cargo.toml` is `name = "solveig"` with its binary at `src/main.rs`, and it
doubles as the workspace root. This differs cosmetically from earlier drafts of
this diagram; the responsibility split (thin CLI over the driver, CLI as the
only diagnostic renderer) is what matters and is satisfied. Do not move it.

`solveig-codegen` and `solveig-rt` are cancelled and must not be created.

## Phase order

```
G ✅ → M ✅ → H(≤H21) ✅ → R ✅ → I ✅ → P ✅ → J ✅ → S ✅ → L ✅ → O ✅ → U ✅ → T ✅ → V
```

**Reordering rationale (v5, owner decision).** VM work is prioritised over
tooling: after the Phase R repair the language's execution model is the thing
holding back real programs, not the editor. Packages (S) sit just before IO
depth (L) so that L's large API surface is written into `std.*` once rather
than into `prelude.*` and then renamed — that ordering costs nothing and saves
renaming every new module plus every import in examples and goldens. The
formatter (T) and performance (O) come last: both are additive and neither
blocks anything.

**2026-08-11 owner amendment (decision #87).** The REPL is deferred until
after P and J. P gives all IO-facing code its final `IO e a` signatures, and J
provides the interruption/masking mechanism that N2 should integrate rather
than precede. Building N afterward avoids migrating its retained runtime,
errors, and interruption handling twice. P must still precede J.

**2026-08-20 owner amendment (decision #119).** Phase U establishes the core
operator/Prelude contract and practical stdlib before formatter work. Phase T
is deferred, not cancelled, until U completes. Mixfix syntax is not part of U.

- **M ✅ — Runtime safety fix.** GC root audit, trampolined IO.
- **H ✅ (H1–H21) — Editor support.** CST foundation plus the LSP. H22 deferred,
  H23 superseded by R10/R11, H24 moved to Phase T.
- **R — Repair (hard gate).** Inference correctness (THIH predicate split), CST
  structure, the R5b repair of R5's second parser, `solveig-ide` extraction, one
  position-resolution path, snapshot concurrency, test-suite quality.
- **I — VM core.** One continuation stack, `Runtime`/`Process`, generational GC,
  blackholing, preemption, scheduler, IO offload.
- **P — IO error model.** Bifunctor `IO e a`.
- **J — Concurrency.** Channels, interruption with masking, timers, sockets,
  the downloader acceptance program.
- **N — REPL.** Persistent and interruptible over the final P/J runtime model.
- **S — Packages.** `solveig-package`, prelude as an implicit library shipped in
  `lib/`, stdlib split, read-only dependency semantics.
- **L — IO depth.** Handles, bytes, environment, process, time.
- **U — Core libraries.** Ordinary operators, coherent Prelude, collections,
  parsing/JSON, HTTP/HTTPS, and an integrated practical acceptance package.
- **T — Formatter.** `solveig fmt` over the CST with hard round-trip gates.
- **V — Module boundaries and practical stdlib.** Package-internal visibility,
  coherent instances, total strict foundations, one scoped stream/error/resource
  model, and complete general-purpose IO and data APIs.
- **O — Performance.** Benchmarks, dictionary specialization, dispatch hygiene.
- **I — VM core.** Continuation discipline, Runtime/Process, generational GC,
  scheduler, spawn.
- **P — IO error model.** Bifunctor `IO e a` migration.
- **J — Concurrency.** Channels, interruption, non-blocking sockets,
  the downloader acceptance program.
- **N — REPL.** Persistent and interruptible over the final P/J runtime model.
- **L — IO depth.** Handles, bytes, environment, process, time, filesystem.
- **O — Performance.** Benchmarks, dictionary specialization, interpreter work.

Cancelled: **E** (native backend), **F** (superseded by H), **K**
(parallelism → PARALLELISM_NOTE.md).

**R is a hard gate**: nothing later starts until its exit criteria hold. Within
R the order matters and is not cosmetic — R3/R4 (trustworthy spans, explicit
comment attachment) and R5b.2 (span containment) must precede R9 (single
position-resolution path), because the heuristics R9 deletes exist to compensate
for exactly the span defects those tasks fix. **R5b precedes R6**: it repairs a
second parser introduced by R5, and every later task in the crate builds on the
lowering layer.

P precedes J because channel operations need the final `IO e a` signatures.
J precedes N because J's general interruption and masking machinery becomes
the one mechanism used by REPL Ctrl-C; the REPL then targets the final IO and
concurrency model rather than carrying a transitional runtime API.
S precedes L so the new IO surface is named `std.*` from the start, and precedes
T so the formatter can refuse dependency files.

## Global invariants — check before marking ANY task done

- **I1. Green suite.** `cargo test` passes as the fast gate and
  `cargo xtask test all` passes as the complete gate; golden run output is
  byte-identical unless the task explicitly authorizes a change (recorded in
  DECISIONS.md).
- **I2. No panics on user input.** `panic!`/`unwrap`/`expect` only for internal
  invariants, message prefixed `ICE:` and stating the invariant.
- **I3. No stringly-typed identity, no global name state.** Identity is
  `Symbol`/`DefId`/`TyConId`/`TyVarId`; names live in `Names`, threaded.
- **I4. Diagnostics are structured.** The driver returns them; only the CLI and
  the LSP render them.
- **I5. Typed artifacts survive.** Per-module elaborated core with spans and
  types is retained by the driver.
- **I6. Format and lints.** `cargo fmt --check` and
  `cargo clippy --workspace --all-targets -- -D warnings` clean.
- **I7. Core linter.** `--verify-core` runs in every test run.
- **I8. GC safety.** The rooting discipline is always in force: no `Value` may
  be held across a potential allocation without being reachable from the
  documented root set (`Roots`). Under a copying collector an unrooted value is
  a stale pointer, not merely a leak. The package-scoped
  `SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm` run is one way of checking
  this and is required when a task touches the runtime, at every phase gate
  following runtime work, and in CI on every commit — not on every task.
- **I9. Deterministic tests.** Concurrency tests use the scheduler's
  deterministic mode and virtual time. No sleeps for synchronization, no
  wall-clock assertions.
- **I10. Type registry.** Adding, removing or unifying a compiler/VM type
  requires a TYPE_REGISTRY.md edit in the same commit.
- **I11. CST losslessness (new, from Phase H on).** Reconstructing text from
  the CST equals the source file, byte for byte, for every `.sv` in the
  repository.
- **I12. Surface-area discipline.** No construct from decision 28's "no" list.
  New syntax requires a DECISIONS entry justifying why existing constructs
  cannot express it.
- **I13. Architecture (new).** Every module lives in the crate whose
  one-sentence responsibility it serves (ARCHITECTURE.md §2). No upward or
  sibling dependencies. Exactly one position-resolution path. Exactly one
  implementation per algorithm.
- **I14. Purity of module artifacts (new, from Phase R task R6).** A module's
  checked artifacts are a pure function of its source plus its dependencies'
  APIs. No pass may reintroduce cross-module mutable accumulation — that is what
  makes lazy per-file IDE features possible.

## Working rules for the executing LLM

- **One task per session.** Do exactly one, fully, including tests, then update
  PROGRESS.md and commit.
- **Read before writing.** Task spec, its Context pointers, and the actual
  source.
- **Follow CODE_GUIDE.md.** Audit your diff against §§10–11 before finishing.
- **Follow THEORY.md.** Cite the reference in a comment at the implementing
  function. Do not invent algorithms.
- **Consult TYPE_REGISTRY.md before defining any type.**
- **Small, reviewable commits** within a task (`M2.1`, `M2.2`, …).
- **Never delete a test to make it pass.**
- **Never leave the build red between sessions.**
- **No drive-by refactors.** Log to PROGRESS.md Backlog.
- **When blocked or surprised, stop.** OPEN QUESTION in DECISIONS.md, `[!]` in
  PROGRESS.md, ask the owner.
- **Behavior-preserving means behavior-preserving.** Phases M, H part 1 and
  tasks I1–I6 must not change observable program behavior.

## File map

- PLAN_OVERVIEW.md — this file.
- ARCHITECTURE.md — layer responsibilities, dependency rules, the
  anti-dumpster test, the single position-resolution path. **New in v4.**
- LIBRARIES.md — approved dependencies and what they replace. **New in v4.**
- CODE_GUIDE.md — binding Rust rules, strict clippy config, the `ice!`
  convention.
- TYPE_REGISTRY.md — blessed type per concept per stage.
- THEORY.md — required references per topic.
- EDITOR_SUPPORT.md — editor tooling strategy behind Phase H.
- PARALLELISM_NOTE.md — why parallelism is deferred and how to add it.
- PHASE_M / PHASE_H / PHASE_I / PHASE_N / PHASE_P / PHASE_J / PHASE_L /
  PHASE_O / PHASE_U_CORE_LIBRARIES / PHASE_V_MODULES_STDLIB — phase
  specifications.
- state.toml — sole source of truth for current task state and dependencies.
- CURRENT.md — generated human-readable status; never edited directly.
- tasks/ and checkpoints/ — bounded task contracts and resumable state.
- decisions/ — individual ADRs after the frozen #1–#176 decision log.
- PROGRESS.md and DECISIONS.md — frozen historical implementation records.
- SOLVEIG_REVIEW_2.md, SOLVEIG_REVIEW_3.md — the reviews that motivated v2/v3
  and v4. SOLVEIG_REVIEW_3.md is required reading before Phase R.
- historical/ — completed and superseded phase files. Reference only.
