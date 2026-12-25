# PROGRESS.md — historical implementation record through 2026-11-10

> **Frozen historical record.** Do not use this file to select or track current
> work. `plan_v3/state.toml` is the sole task-status authority;
> `cargo xtask agent start` prints the active task and bounded context. New work
> records completion in its task packet and fingerprinted evidence.

Rules:
- Update this file at the END of every task, in the same commit as the work.
- Statuses: `[ ]` not started · `[~]` in progress · `[x]` done ·
  `[-]` inactive (deferred/cancelled/superseded, with an inline reason) ·
  `[!]` BLOCKED (must have a DECISIONS.md entry explaining why).
- A task is `[x]` only if: its acceptance criteria hold, global invariants
  I1–I14 (PLAN_OVERVIEW.md) hold, the diff was audited against CODE_GUIDE.md
  §§10–11 and ARCHITECTURE.md §4, TYPE_REGISTRY.md was updated if any type
  changed, and the "Session log" below has an entry.
- Never reorder or renumber tasks. Add discovered work to Backlog, not
  inline.

## Phase 0 — Test harness
- [x] 0.1 Workspace hygiene
- [x] 0.2 Library entry point (run_project_capture)
- [x] 0.3 Golden end-to-end run suite
- [x] 0.4 Golden diagnostics suite
- [x] 0.5 Checker API-level golden types
- [x] 0.6 Exhaustiveness unit tests
- [x] 0.7 VM micro-tests

## Phase A — Foundations
- [x] A1 Session, Symbol, SourceMap
- [x] A2 DiagnosticSink + solveig-report
- [x] A3 Session/FileId through lexer/parser + recovery
- [x] A4 ResolveError + DefId + resolution side tables
- [x] A5 KindError spans; all phases → sink; phase gates
- [x] A6 Crate moves/renames
- [x] A7 File splits

## Phase B — Representations
- [x] B1 Typed identity (IDs + tables) in core AST
- [x] B2 Stratified types; forall-with-context; HRT subtyping w/ givens
- [x] B3 Primitive types; compiler-defined Bool; PrimTys
- [x] B4 VM identity cleanup; Trap → RuntimeError
- [x] B5 Exhaustiveness on DataEnv; redundancy warnings
- [x] B6 map_anno/CoreExpr; retained typed trees; hover API

## Phase C — Evidence
- [x] C1 InstanceTable; entail() returning Ev; overlap at table build
- [x] C2 Checker inserts EvAbs/EvApp; placeholder zonking
- [x] C3 Dictionary desugaring in lowering; DELETE class_elab rewrite
- [x] C4 Core linter + --verify-core in all suites
- [x] C5 Per-module checking confirmed; merge only at lowering
- [x] C6 [optional] Orphan warning; default methods

## Phase D — Language surface
- [x] D1 Builtins mechanism (BuiltinId, CallBuiltin, prelude.prim)
- [x] D2 Float/Char/String literals + Value/heap support
- [x] D3 Primitive op builtins (semantics documented)
- [x] D4 Fixity decls, operator lexing/parsing, resolution pass
- [x] D5 Eq/Ord/Num operator classes; delete BinOp typing
- [x] D6 Monadic IO (pure/bind/printLine/readLine; perform main)
- [x] D7 Show; principled display; delete sniffing heuristics
- [x] D8 Diagnostics index + README/docs sweep
- [x] D9 Owner-approved pre-E generic do notation
- [x] D10 Owner-approved instance method equation groups

## Phase E — Backends  [CANCELLED 2026-07-28, see DECISIONS.md #34]
- [-] E1 ANF closure IR (cancelled; may return as optional Backlog work)
- [-] E2 Cranelift skeleton (cancelled — no native backend, decision 12)
- [-] E3 Shadow-stack GC (cancelled — VM keeps its own GC, see Phase K)
- [-] E4 Backend parity (cancelled; REPL moved to Backlog)
- [-] E5 Perceus notes (cancelled — decision 11, permanently out of scope)

## Phase F — LSP  [SUPERSEDED by Phase H, see DECISIONS.md #34]
- [-] F1 superseded by H4–H8
- [-] F2 superseded by H10

## Phase G — Foundation repair  (hard gate: nothing else starts until done)
- [x] G1 Names table replaces the global legacy_* registries
- [x] G2 TyVarId becomes a real identity (not a packed name)
- [x] G3 Driver returns diagnostics; Session outlives compilation
- [x] G4 Interner without Box::leak
- [x] G5 No panics on user-triggerable conditions (holes, cyclic globals)
- [x] G6 Type deduplication (one pattern type) + TYPE_REGISTRY.md
- [x] G7 File splits and module hygiene
- [x] G8 Code guide adoption (clippy config, FxHashMap, module docs, citations)
- [x] G9 Prelude caching [parallel-ok]

## Phase M — Runtime safety fix  (hard gate before H)
- [x] M1 Phase G leftovers (file splits, last Result<_, String>, root CLI retained)
- [x] M2 GC root audit + SOLVEIG_GC_STRESS + the failing IO/GC test
- [x] M3 Trampolined IO machine (constant native stack)

## Phase H — Editor support: CST foundation, then LSP  [v3 REDEFINED, see #49]
### Part 1 — syntax foundation (gate: invariant I11 before Part 2)
- [x] H1 Trivia-aware lexer (comments, blank runs, synthetic layout tokens)
- [x] H2 Event-emitting parser (StartNode/Token/FinishNode/Error)
- [x] H3 The CST (hand-rolled; navigation; text reconstruction)
- [x] H4 CST -> AST lowering (AST stays owned; nodes carry CstId)
- [x] H5 CST goldens
- [x] H6 Type aliases
- [x] H7 Doc comments
- [x] H8 Operator sections and backticks with fixity
### Part 2 — language server and editor integration
- [x] H9 Virtual file system / overlays
- [x] H10 Positions + UTF-8/UTF-16 encoding negotiation
- [x] H11 Checking granularity and single-file mode
- [x] H12 solveig-lsp: lifecycle + diagnostics
- [x] H13 Hover
- [x] H14 Definition, references, symbols
- [x] H15 Semantic tokens
- [x] H16 Typed holes and code actions
- [x] H17 Completion
- [x] H18 Inlay hints
- [x] H19 documentHighlight, folding, selectionRange, signatureHelp, rename
- [x] H20 VS Code extension rewrite (+ documented dev loop)
- [x] H21 TextMate grammar refresh
- [-] H22 Neovim and other editor configs — DEFERRED to Backlog (owner: VS Code
      only for now). The `.sv`/SystemVerilog collision note is preserved there.
- [-] H23 Conformance and robustness harness — SUPERSEDED by R10/R11, which
      cover the same ground with the architecture fixed first.
- [-] H24 Formatting — MOVED to Phase T (its own phase; requires the CST repair
      in Phase R to be safe).

## Phase R — Repair: inference, CST structure, IDE architecture  (hard gate)
### Part 1 — type inference correctness
- [x] R1 Predicate splitting and constrained generalization (THIH split)
- [x] R2 Binding-group hygiene (group ctx, error collection, SCC determinism)
### Part 2 — CST structure
- [x] R3 Trivia ownership and node spans
- [x] R4 Deliberate comment attachment
- [x] R5 Structural cleanups + spans-only CST + text-size/la-arena
### Part 3 — IDE architecture
- [x] R5b Repair R5: CST walk not a second parser; span containment; one parse
      entry point; comment authority; last throwaway Session
- [x] R6 Names non-mutating during check; drop per-definition env clones
- [x] R7 One shared kind unifier (ena); KindMetaId in errors; DK left alone
- [x] R8 Extract solveig-ide from solveig-driver
- [x] R9 One position-resolution path
- [x] R10 IDE robustness: lazy artifacts, bounded token cache, honest failures,
      tracing, dependency hygiene
- [x] R11 Test suite quality: insta, fuzz targets, missing coverage

## Phase S — Packages, prelude as a library, stdlib
- [x] S1 solveig-package: manifest and layout
- [x] S2 Prelude and stdlib ship beside the binary (real paths)
- [x] S3 PackageId through the pipeline; delete is_compiler_prelude_module
- [x] S4 prelude/std split
- [x] S5 Read-only semantics in the IDE
- [x] S6 docs/packages.md

## Phase T — solveig fmt
- [x] T1 Doc construction from the CST
- [x] T2 Layout-sensitive constructs
- [x] T3 Verification: round-trip, idempotence, trivia, width
- [x] T4 CLI: solveig fmt [--check] [--stdin]
- [x] T5 LSP wiring (formatting + rangeFormatting)
- [x] T6 VS Code integration + docs/formatting.md

## Phase U — Core libraries and practical standard library
- [x] U1 Core operator and Prelude contract
- [x] U2 Standard-library foundations and collections
- [x] U3 Parsing and JSON
- [x] U4 HTTP and HTTPS
- [x] U5 Integrated acceptance, documentation, and phase gate
- [x] U6 Bounded tuple syntax and complete Pair removal (owner-added)
- [x] U7 Exhaustive pattern binders in lets, do binds, and lambdas (owner-added)

## Phase V — Module boundaries and practical standard library
- [x] V1 Complete package-internal visibility, explicit exports/private names,
      precise imports/re-exports, opaque data types, and coherent instances
- [x] V2 Complete the total strict foundation: typed/showable errors, core
      typeclasses and laws, stack-safe List, Text/Bytes and builders, Path,
      Duration, scoped Stream, and the full persistent collection family
- [x] V3 Complete the practical library: filesystem, process, time, randomness,
      structured concurrency, testing, parser facades, JSON codecs, streaming
      HTTP/networking, and pleasant high-level APIs
- [x] V4 Migrate Prelude, std, examples, and documentation; complete API,
      compatibility, law, model, stack, cancellation, GC, and performance gates

## Phase I — VM core: continuations, processes, generational GC  [v3 REDEFINED]
- [x] I1 Continuation discipline (no Rust-stack re-entry)
- [x] I2 Split Runtime from Process; StepOutcome
- [x] I3 Object layout for a copying collector (design first, in docs/vm.md)
- [x] I4 Generational GC: nursery, minor collections, write-barrier list
- [x] I5 Blackholing global thunks
- [x] I6 Preemption and safe points; deterministic mode
- [x] I7 Scheduler and spawn
- [x] I8 Blocking IO off the scheduler thread; deadlock detection
- [x] I9 Debugger forward-compatibility (hooks only, no DAP)
- [x] I10 docs/vm.md

## Phase N — REPL  [DEFERRED UNTIL AFTER J — decision #87]
- [-] N1 Evaluation model (pending; reactivate after J)
- [-] N2 Interruptible evaluation (pending; reactivate after J)
- [-] N3 Show and errors (pending; reactivate after J)
- [-] N4 Editing experience (pending; reactivate after J)

## Phase P — Bifunctor IO and the error model
- [x] P1 Never and empty data declarations
- [x] P2 IO e a in the compiler
- [x] P3 Prelude migration (Task alias, IOError, catchError/mapError, bracket)
- [x] P4 Defects (error, div-by-zero, exhaustion; catchDefect)
- [x] P5 docs/errors.md

## Phase J — Concurrency  [v3 SIMPLIFIED]
- [x] J1 Channels (first mutable heap object; write barrier; GC tracing)
- [x] J2 Interruption and cancellation (mask — do not hand-wave)
- [x] J3 Timers and virtual time
- [x] J4 Structured combinators (withThread, race, concurrently, timeout)
- [x] J5 Non-blocking sockets
- [x] J6 Acceptance program: concurrent downloader (plain HTTP, #97)
- [x] J7 docs/concurrency.md

## Phase L — IO depth
- [x] L1 Handles and streaming
- [x] L2 Byte-oriented handle and file operations (Bytes core moved to J5 by #95)
- [x] L3 Environment, filesystem, process
- [x] L4 Time and randomness
- [x] L5 Capstone example

## Phase O — Performance
- [x] O1 Benchmark suite and baselines (first; nothing lands without numbers)
- [x] O2 Dictionary specialization
- [x] O3 Specialization of constrained functions [measure first]
- [x] O4 Interpreter dispatch hygiene (+ const size assertions)
- [x] O5 Superinstructions [measure first]
- [x] O6 smallvec on hot small collections [measure first]
- [-] Register machine and ANF — CANCELLED (owner decision, see #62)
- [-] NaN-boxing / pointer tagging — not scheduled (see #62)

## Phase K — Parallelism  [CANCELLED 2026-07-28, see DECISIONS.md #50]
- [-] K0–K6 cancelled. Concurrency only (decision 25). The analysis, the three
  rules that keep parallelism addable, and the four design options are
  preserved in PARALLELISM_NOTE.md.

## Backlog (discovered, not scheduled — do not do without owner sign-off)
- Function-valued projection aliases can over-apply callable metadata at runtime
  (Decision #159). Minimized V3 discovery: `data FunctionBox a = FunctionBox
  (a -> Bool)`, `runBox : forall a. FunctionBox a -> a -> Bool`,
  `runBox (FunctionBox f) = f`, `applyBox : forall a. FunctionBox a -> a -> Bool`,
  `applyBox = runBox`, and `applyBox (FunctionBox (const True)) ()` pass core
  verification then trigger `ICE: over-application of function reference
  (arity 1, got 2)`. Explicitly applying the projected function in `runBox`
  avoids it. V3 codec eliminators use the explicit application and have runtime
  coverage; investigate canonical arity/lowering separately rather than adding
  codec-specific VM handling.
- Profile the Phase-U compiler/front-end cost and make shipped library checking
  selective or reusable. The U5 exit benchmark measured the cold public
  compiler pipeline at 222.91 ms versus 65.277 ms at Phase O, and the existing
  repeated-editor-edit bounded-state test took 279.69 seconds. VM-only kernels
  stayed close to Phase O, so first measure implicit-package checking,
  whole-program merge/lowering, and cache invalidation rather than tuning the
  interpreter. This is now over the Backlog's existing ~200 ms salsa trigger,
  but adopt no framework until profiling shows the recomputation source.
- (v4) Neovim and other editor configs (was H22). Note when doing it: `.sv`
  collides with SystemVerilog in Neovim's default filetype detection.
- (v4) Non-ASCII identifiers. Needs `unicode-ident` for UAX #31 classes, NFC
  normalization at intern time, and bidi-control rejection (Trojan Source).
  Blocked on a language decision: the case-based constructor/variable
  distinction cannot express constructors in caseless scripts, so a naive
  widening ships half a feature. Widening an identifier class is backward
  compatible, so deferring costs nothing.
- (v4) salsa. Revisit only if, after Phase R, full re-check exceeds ~200 ms on a
  real project AND profiling shows recomputation of unchanged work.
- (v4) On-disk bytecode / artifact caching (needs a serialization crate).
- (v4) Package registry, version resolution, lockfiles, git dependencies.
- First-class builtin cons operator. `::` currently lowers directly to `Cons`
  in infix syntax, but the parser rejects `(::)` in expression/operator
  position, preventing definitions such as `testFunc x = (::) x`. Reify the
  builtin as the same constructor identity while preserving the reservation
  against user-defined colon operators; do not paper over it with a Prelude
  wrapper.
- Separate compiler-library import role from IDE edit ownership. The current
  `PackageKind` makes the shipped `prelude`/`std` packages non-local even when
  their own directory is opened as the project, so manual edits work but
  rename, code actions, and future formatting remain refused. Preserve
  Prelude self-import avoidance while allowing an explicitly opened compiler
  library to opt into local editor mutations.
- (v3) ANF for the closure IR — still optional; would simplify the bytecode
  compiler and clarify safe points.
- (v3) MVar and semaphores — deliberately excluded by decision 28; revisit only
  if a real program demonstrably needs them.
- (v3) DAP debugger — hooks preserved in I8, implementation unscheduled.
- (v2) ANF for the closure IR: cancelled as a phase, retained as optional work
  that would simplify the bytecode compiler and clarify safe points.
- (v2) A REPL on the VM (was E4). Wants Phase I's scheduler and Phase H's
  driver API first.
- (v2) Doc-comment capture in the parser, if H5 finds it non-trivial.
- (v2) STM (decision 18), OTP-style supervision (decision 15), extensible
  exception hierarchy (needs existentials).
- Forcing `example_project/src/stressTestTwo.sv::runStressTestTwo` currently
  panics in the VM with integer multiplication overflow. The `stress_two`
  golden case pins the module's deterministic `benchPipeline` instead; decide
  later whether overflow should wrap, trap as a RuntimeError, or remain an ICE.
- Ambiguous imported terms were resolved in A4: they now produce structured
  resolver diagnostics, and the `tests/golden/diag/ambiguous_import` fixture is
  live.
- Cyclic import diagnostics were stabilized in A4 by sorting reported modules
  before constructing the structured resolver diagnostic. The diagnostics
  golden runner's canonicalization remains as harmless historical belt-and-
  suspenders normalization.
- Do-notation pattern binds are deferred after D9. Initial future design should
  likely allow only exhaustive patterns, desugaring `pat <- action` to
  `bind action (fun tmp => case tmp of pat => ...)` and relying on the existing
  exhaustiveness checker; refutable pattern failure semantics, `MonadFail`, or
  explicit `else` syntax remain separate owner decisions.
- The D6 CLI stdin/argv deferral was resolved by the owner-approved pre-D8 IO
  practicality pass on 2026-07-24. CLI IO mains now use streaming process
  stdin/stdout, program args are passed after `--`, capture helpers still
  support deterministic supplied stdin/args, and text-file IO builtins are
  available. See DECISIONS.md #30.

## Session log (append one entry per work session)
Format:
```
### <date> — <task id> <status after session>
Did: ...
Suites: run=<pass/fail> diag=<pass/fail> unit=<pass/fail> fmt+clippy=<pass>
        core-lint=<n/a|pass> gc-stress=<pass | n/a: task did not touch runtime>
        cst-roundtrip=<n/a|pass>
Naming check: `grep -rn "fn <new fn names>" crates/` returns one hit each
Guide audit: clean | fixed: <what>
Architecture: owning crate = <crate>, one-sentence responsibility served = <...>
Type registry: unchanged | updated: <what>
Libraries added: none | <crate> (LIBRARIES.md approved / owner-approved)
Deviations: none | see DECISIONS.md #<n>
Next: ...
```

### 2026-07-23 — 0.1 BLOCKED
Did: Added `base` and `surface` to workspace members; moved the root crate to
edition 2024; removed root `chumsky`/`slab` dependencies; removed `surface`'s
`chumsky` dependency by replacing `SimpleSpan` with a local `Range<usize>`
span alias; removed dead `syntax/src/context.rs`, `syntax/src/test_inference.rs`,
and `pub mod test_inference;`. Captured `example_project` stdout before edits
and verified post-edit stdout is byte-identical (`()` newline; SHA-256
`71d200d8ffab1b98ab940769da680c27d48873242f3f141a4910e6e10766e84b`).
Suites: run=pass diag=n/a unit=pass lint=fail
Deviations: see DECISIONS.md #3
Next: Owner decision: either authorize fixing the pre-existing clippy failure
outside the narrow 0.1 task, or explicitly schedule/grandfather clippy debt so
0.1 can be closed under the current Phase 0 acceptance criteria.

### 2026-07-23 — 0.1 DONE
Did: Resolved the owner-authorized clippy blocker from DECISIONS.md #3 by
replacing `PayloadStore::reserve_span`'s `reserve` + unsafe `set_len` growth
with initialized `Value::Unit` slots. This removes the denied
`clippy::uninit_vec` failure while preserving payload span behavior; callers
still overwrite newly reserved spans before publishing them. Re-ran the
workspace hygiene gates and confirmed `example_project` stdout remains
byte-identical to the captured baseline (`()` newline; SHA-256
`71d200d8ffab1b98ab940769da680c27d48873242f3f141a4910e6e10766e84b`).
Suites: run=pass diag=n/a unit=pass lint=pass
Deviations: see DECISIONS.md #3 and #4
Next: 0.2 Library entry point (`run_project_capture`).

### 2026-07-23 — 0.2 DONE
Did: Added a root library crate entry point and re-exported
`run_project_capture(root: &Path, entry: &str) -> Result<String, String>`.
Refactored the existing CLI path so compilation captures `Machine::exec`'s
rendered result internally, then the CLI prints that string, preserving stdout.
Added an integration test that imports `solveig_lang::run_project_capture` and
asserts `example_project` captures as `()`.
Suites: run=pass diag=n/a unit=pass lint=pass
Deviations: none
Next: 0.3 Golden end-to-end run suite.

### 2026-07-23 — 0.3 DONE
Did: Added `tests/golden_runner.rs`, which discovers
`tests/golden/run/<case>/src/main.sv`, runs each case through
`run_project_capture`, compares exact output to `expected.txt`, and supports
`UPDATE_GOLDEN=1` regeneration. Seeded 16 run cases:
`binary_tree`, `brainfuck`, `knapsack`, `mergesort`, `nqueens`, `quicksort`,
`smoke_arith`, `smoke_hrt`, `stress_one`, `stress_two`, `sudoku`,
`tc_classes`, `tc_cool`, `tc_import`, `tc_superclass`, and `treemap`.
Verified a temporary `nqueens` expectation break reports the case name,
lengths, first differing byte, and previews, then regenerated/reverted it.
Suites: run=pass diag=n/a unit=pass lint=pass
Deviations: see DECISIONS.md #5
Next: 0.4 Golden diagnostics suite.

### 2026-07-23 — 0.4 DONE
Did: Added `tests/diagnostics_golden_runner.rs`, which discovers live
`tests/golden/diag/<case>/` fixtures, runs each through the built CLI, strips
ANSI escapes, normalizes workspace paths, supports `UPDATE_GOLDEN=1`, and
compares rendered diagnostics to `expected.txt`. Seeded live cases for parse
errors, `TC0001`, `TC0002`, `TC0003`, `TC0005`, `TC0009`, `TC0011`, `TC0013`,
`TC0014`, `TC0015`, `TC0016`, cyclic imports, and a missing entry file. Added
an ignored `ambiguous_import` fixture/test for today's resolver panic and
canonicalized cyclic import ordering in the harness after discovering unstable
SCC output.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: see DECISIONS.md #6 and #7
Next: 0.5 Checker API-level golden types.

### 2026-07-23 — 0.5 DONE
Did: Factored the compile path through a shared `check_project_modules` helper
and exposed `checked_project_schemes(root)` from the root library so tests can
pin checked `Scheme::pretty()` output before lowering. Added
`tests/golden/types/checker_api/src/main.sv` with polymorphic locals, prelude
`map`/`foldr`, rank-2 use, constrained functions, local `Functor`/`Eq`
instances, and superclass entailment through `Ord`. Added
`tests/checker_type_golden.rs` with 20 readable scheme assertions over prelude
and fixture definitions.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: see DECISIONS.md #8
Next: 0.6 Exhaustiveness unit tests.

### 2026-07-23 — 0.6 DONE
Did: Added an in-crate table-driven unit test for
`syntax::inference::exhaustiveness::check_case`. The table covers Bool
complete/incomplete matches, nested `Maybe`/`Just` witnesses, list cons depth
2 missing the singleton case, open `Int` literals requiring a wildcard, a
`Pair Bool Bool` match with 3 of 4 cases covered, and wildcard-first coverage.
The test asserts the current witness strings: `False`, `Just (Just False)`,
`_ :: []`, `_`, and `MkPair False False`.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: 0.7 VM micro-tests.

### 2026-07-23 — 0.7 DONE
Did: Added in-crate VM micro-tests in `runtime` using hand-built closure IR
programs. The tests pin tail-recursive countdown to depth 5,000,000 plus
`TailCallKnown` lowering, partial application of a 3-argument function, GC
survival while building and folding a 40,000-node list, and global thunk
dependency evaluation/resume order. Verified the tail-call guard once by
temporarily lowering a tail-position known call as `CallKnown` and confirming
the countdown test failed, then reverted the sabotage.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Phase A begins with A1 Session, Symbol, SourceMap.

### 2026-07-23 — A1 DONE
Did: Added the `base` foundations for Phase A: `Symbol(u32)` and a
dependency-free session interner, `FileId`, `Span`, `FileSpan`, `SourceFile`,
`SourceMap`, and `Session` with interior-mutable interner/source-map access and
a diagnostic sink. Added unit tests for interning round-trips and multiline
`line_col` lookup including EOF/trailing-newline cases. Renamed the old
string-keyed diagnostic span to `LegacyFileSpan` so current checker diagnostics
keep compiling until A2/A3 thread the canonical file spans.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: see DECISIONS.md #9
Next: A2 DiagnosticSink + solveig-report.

### 2026-07-23 — A2 DONE
Did: Replaced the old renderer-coupled diagnostic structs in `base` with
backend-neutral `Severity`, `Diagnostic`, `Label`, and `DiagnosticSink`
types over canonical `FileSpan`. Refactored `TypeError::to_diagnostic` through
a single `DiagnosticParts` path so `InstanceMethodTypeMismatch` composes from
its cause generically, and moved ariadne rendering into a new `solveig-report`
crate. Threaded `FileId` through the current type-checking, exhaustiveness,
and typed-hole diagnostic bridge while preserving rendered CLI diagnostics.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: A3 Session/FileId through lexer/parser + recovery.

### 2026-07-23 — A3 DONE
Did: Threaded `Session` and `FileId` through project loading, lexing, parsing,
and the current driver bridge. Lexer token payloads and all surface AST names
now use interned `Symbol`s, `ParsedModule` records its `FileId`, and parser
errors are pushed as structured `PAR0001` diagnostics with real token spans.
Added top-level parser recovery so multiple broken definitions can be reported
from one file, updated the parse-error golden, and added a two-parse-errors
diagnostic fixture. Removed parser-side ariadne rendering from `surface`; the
driver renders parse/type/hole diagnostics through the session `SourceMap`.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: A4 ResolveError + DefId + resolution side tables.

### 2026-07-23 — A4 DONE
Did: Added deterministic `ModuleId`/`ModuleTable` and replaced resolver/project
`SymbolId` identity with `DefId`. Introduced structured `ResolveError`
diagnostics for ambiguous imports, unknown modules/names, duplicate
definitions, class arity, signature arity, and cyclic imports. Resolver
lookups now operate on `DefId`, record per-module `(FileSpan, DefId)`
resolution side tables, and convert to legacy dotted core strings only through
`defid_to_legacy_string`. Import declarations now carry spans for module
diagnostics, the ambiguous-import fixture is live, and new goldens cover
missing imports, duplicate definitions, and class arity.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: A5 KindError spans; all phases push to the sink; phase gates.

### 2026-07-23 — A5 DONE
Did: Added diagnostic conversion through `IntoDiagnostic` for parse, resolve,
kind, and type errors, plus `KIND000x` diagnostics for structured `KindError`.
Threaded contextual `FileSpan`s into kind errors from signatures, data
definitions/constructors, classes, and instances. Reworked the driver so
resolve/kind/type/hole errors are pushed into the session and emitted once at
the phase gate; dependency-independent modules continue after a failure while
dependents are skipped. Added diagnostic goldens for a signature kind error
and two imported modules failing in one run.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: see DECISIONS.md #10
Next: A6 Crate moves and renames.

### 2026-07-23 — A6 DONE
Did: Moved the workspace into the Phase A crate layout:
`base`→`crates/solveig-base`, `core`→`crates/solveig-ast`,
`surface`→`crates/solveig-syntax`, `syntax`→`crates/solveig-check`,
`lowering`→`crates/solveig-lower`, `runtime`→`crates/solveig-vm`, and
`solveig-report`→`crates/solveig-report`. Split the former root compiler code
into `solveig-resolve` for resolver/module graph/API ownership and
`solveig-driver` for project loading, embedded preludes, orchestration, and
the `Compilation` API. Renamed the root package/binary to the thin `solveig`
CLI and updated integration tests to import `solveig_driver` / run the
`solveig` binary.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: A7 File splits.

### 2026-07-23 — A7 DONE
Did: Split the remaining large Phase A files mechanically while preserving
their public module paths and behavior. `solveig-check` now has
`inference/type_infer/{mod,env,elaborate,constraints,subtype,pattern_check,check,infer}.rs`
and `inference/class_elab/{mod,names,dict_synth,rewrite}.rs`. `solveig-resolve`
now has `resolver/{mod,terms,types,constructors,classes,module}.rs`, grouping
resolver methods by reference kind plus module orchestration. The split uses
same-module include fragments so private helper visibility and item bodies stay
mechanical.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: see DECISIONS.md #11
Next: Phase A exit-audit cleanup before B1: classify the remaining non-ICE
checker/class-elaboration panics and raw unwraps, either converting
user-triggerable paths to diagnostics or marking true internal invariants with
`ICE:` messages.

### 2026-07-23 — Phase A exit audit DONE
Did: Resolved the A7 follow-up audit before starting Phase B. Replaced
checker `todo!` panic paths in subtype/constructor-pattern forcing with
ordinary type-error returns, using existing diagnostics where spans are
available. Replaced the case-result existential panic with
`MissingCaseResultExistential`. Converted raw checker unwraps and true
post-checker invariant panics in kind inference, type inference, context
manipulation, class elaboration, and the exhaustiveness test helper to
`ICE:`-prefixed `panic!`/`expect` messages. The strict audit grep over
resolve/check/driver now finds no raw `.unwrap()`, no `todo!`/`unimplemented!`,
and no non-ICE panic/expect messages.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: see DECISIONS.md #12
Next: B1 Typed identity in the core AST.

### 2026-07-23 — Plan sync DONE
Did: Audited all files under `plan/` after noticing the A7 session log had
been appended but the Phase A checklist still showed `A7 File splits` as
unchecked. Updated the checklist to mark A7 done and refreshed the backlog notes
for ambiguous imports and cyclic import ordering now that A4 resolved them.
Left historical session-log wording and append-only DECISIONS entries intact.
Suites: run=n/a diag=n/a unit=n/a lint=n/a
Deviations: none
Next: B1 Typed identity in the core AST.

### 2026-07-23 — B1 IN PROGRESS
Did: Started the typed-identity migration with a build-green scaffolding slice.
Moved the shared `ModuleId`/`DefId` identity into `solveig-ast` and updated
resolver/driver imports to use that single definition. Added B1 ID wrappers
`TyVarId`, `EvarId`, `TyConId`, `CtorId`, `ClassId`, and `KindMetaId`, plus
initial `TyConTable`, `CtorTable`, and `ClassTable` scaffolding with an AST
unit test. Introduced `Ty` as the core type enum name while keeping
`TypeExpr` as a temporary compatibility alias, and added `Kind::Meta` with
compatibility arms in current kind inferencers.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating checker context and core AST consumers from
string universals/existentials and legacy term/constructor strings onto the
new IDs, then delete the compatibility shims.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by removing the stringly
`Kind::Var` compatibility path from `solveig-ast`. Migrated signature kind
inference, class kind inference, and data kind inference to allocate, solve,
promote, substitute, and report kind metas by `KindMetaId` instead of formatted
`?k...` strings. Updated resolver-side local class parameter seed kinds to use
unique high `KindMetaId` placeholders before class inference.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating core type identity from `String` payloads to
`TyVarId`/`EvarId`/`TyConId`, then carry `CtorId`/`VarRef` through term and
constructor consumers.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by moving the checker's ordered
context existential entries and the typechecker's evar solution map from
legacy `a^n` strings to `EvarId`. Centralized the temporary legacy
`TyExVar(String)` bridge in `solveig-ast` (`legacy_evar_name`,
`legacy_evar_id`, `TypeExpr::make_evar`) and deleted the old
`fresh_evar_name` formatter from the checker. Added unit coverage for the
legacy evar bridge and for context application/lookup by `EvarId`.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating universal type-variable context entries and
`TyForAll` binders to `TyVarId`, then replace `TyCon(String)`/constructor
term references with resolver-built `TyConId`/`CtorId` tables.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by moving the checker's ordered
context universal entries to `TyVarId` keys while retaining a temporary legacy
display/source name for compatibility with `TypeExpr::TyVar(String)` and
`TypeExpr::TyForAll(String, ...)`. Added the matching `solveig-ast` bridge
helpers (`legacy_tyvar_name`, `TypeExpr::make_var_id`), generated top-level
generalization binders through `TyVarId`, and added unit coverage for the AST
bridge plus context lookup/kind lookup by universal ID.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating `TypeExpr::TyVar` and `TypeExpr::TyForAll`
payloads themselves from legacy strings to `TyVarId`, then replace
`TyCon(String)`/constructor term references with resolver-built
`TyConId`/`CtorId` tables.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by changing
`TypeExpr::TyExVar` from a legacy `String` payload to `EvarId`. Removed the
checker-side legacy evar decoder and string-keyed evar context helpers, added
`TypeExpr::substitute_evar`, and changed `occurs_check` to accept an `EvarId`
and match only existential variables. Updated holes, subtype/inference,
context application, kind helpers, exhaustiveness, and class-elaboration name
mangling to consume evar IDs directly. Recorded the old occurs-check
conflation in DECISIONS.md #13.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating `TypeExpr::TyVar` and `TypeExpr::TyForAll`
payloads from legacy strings to `TyVarId`, then replace `TyCon(String)` and
constructor term references with resolver-built `TyConId`/`CtorId` tables.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by changing `TypeExpr::TyVar`,
`TypeExpr::TyForAll`, and `Scheme.quantifiers` from legacy `String` payloads
to `TyVarId`. Added a temporary reversible legacy tyvar display/source bridge
so common source names and existing golden output remain stable until B1's
table-backed pretty-printing lands. Updated signature/data/class kind
inference, bidirectional type inference/subtyping, constraints, holes,
exhaustiveness, resolver elaboration, and class elaboration substitutions to
key universal type variables by `TyVarId`.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating `TyCon(String)` and constructor/term
references to resolver-built `TyConId`/`CtorId` tables, then replace the
temporary display bridges with table-backed pretty-printing.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by changing `TypeExpr::TyCon`
from a legacy `String` payload to `TyConId`. Added a temporary legacy
type-constructor registry bridge so resolver-built names, string-keyed kind
environments, exhaustiveness grouping, class-elaboration mangling, and existing
pretty/golden output continue to line up until resolver-owned `TyConTable`
lookup is threaded through. Updated surface type resolution, data/signature/
class kind inference, context kind lookup, primitive `Int`/`Bool` helpers, and
dictionary type synthesis to construct or display type constructors through
the bridge.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by replacing constructor term references and constructor
metadata with resolver-built `CtorId`, then migrate term variables to
`VarRef`/`DefId` and retire the temporary display bridges once table-backed
pretty-printing is available.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by changing constructor
occurrences in `TermExpr::Con` and `Pattern::Con` from legacy `String` payloads
to `CtorId`. Added a temporary legacy constructor registry bridge so resolver
output, checker constructor lookup, exhaustiveness matrices, synthetic
dictionary constructors, and lowering's current string-keyed tag table can
continue to interoperate while behavior and goldens stay stable. Updated
resolver term/pattern construction, type inference, pattern checking,
class-elaboration dictionary synthesis, exhaustiveness lowering, expression
zonking, and lowering to register or display constructor IDs at the current
string-map boundaries.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by carrying `CtorId` into constructor metadata/tag tables
instead of string-keyed `constructor_types`/`constructor_arities`, then migrate
term variables to `VarRef`/`DefId` and retire the temporary display bridges
once table-backed pretty-printing is available.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by carrying `CtorId` through
constructor metadata and runtime tag tables. `ResolvedModule::constructor_types`
and `TypeCheckEnv::constructor_types` are now keyed by `CtorId`, `ConstructorDef`
records its `id`, exhaustiveness uses `CtorId` internally for constructor
heads, hole suggestions render constructor IDs through the temporary bridge,
and lowering/closure IR/bytecode/VM display now pass `CtorRuntimeInfo { ctor,
tag, arity }` instead of `(String, tag, arity)` tuples.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating term variables to `VarRef`/`DefId`, then thread
resolver-owned tables into pretty-printing and delete the temporary display
bridges.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by changing `TermExpr::Var` from a
legacy `String` payload to `VarRef`. Resolver output now emits local variables
as `VarRef::Local` through a temporary source-name symbol bridge and resolved
global term references as `VarRef::Global(DefId)` while registering their
legacy display names for the current string-keyed checker/lowering maps.
Updated type inference, class elaboration, and lowering to carry `VarRef`
nodes and adapt only at existing display-name boundaries; verified driver
erasure continues to preserve variable nodes with the new payload. Added AST
unit coverage for the temporary term-variable bridge.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by threading resolver-owned tables into pretty-printing and
replacing the remaining string-keyed semantic maps/temporary display bridges.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by changing
`ResolvedModule::tycon_kinds`, `TypeCheckEnv::tycon_kinds`, and the checker's
internal type-constructor kind environment from `HashMap<String, Kind>` to
`HashMap<TyConId, Kind>`. Resolver data-kind inference still uses the existing
string-keyed raw environment internally, but resolved modules now store local
type-constructor kinds by `TyConId`, imported typed APIs convert exported
type constructors back to `TyConId` at the checker boundary, class elaboration
adds synthesized dictionary tycons by ID, and `Context::kind_of_type` looks up
`TyConId` directly instead of round-tripping through display names. Added unit
coverage for ID-keyed type-constructor kind lookup.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating the next semantic maps (`func_schemes` toward
`DefId` and/or class identity toward `ClassId`) and then thread table-backed
pretty-printing to retire temporary display bridges.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by changing
`ResolvedModule::func_schemes`, `TypeCheckEnv::func_schemes`, and the
checker’s internal global function-scheme environment from `HashMap<String,
Scheme>` to `HashMap<DefId, Scheme>`. `TermDefinition` now carries its
`DefId` alongside the existing display/lowering name. Resolver signatures and
function definitions are keyed by real local `DefId`s, global variable
inference looks up `VarRef::Global(def_id)` directly, checked modules preserve
scheme keys by `DefId`, and typed API/import/merge paths pass function schemes
by ID while only converting through display names for user-facing type-golden
output and duplicate messages. Added checker unit coverage for ID-keyed global
function scheme lookup.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating class identity/class method lookup toward
`ClassId`/`DefId`, then thread table-backed pretty-printing to retire the
temporary display bridges.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by carrying `DefId` on
`ClassMethodDef` and using it for class-method term lookup. Resolver class
method definitions now record the real method term `DefId`, class kind
inference preserves that ID when rebuilding kinded method schemes, and type
inference resolves `VarRef::Global(def_id)` class methods by matching
`method.id` instead of comparing full/short method-name strings. Added checker
unit coverage proving class method schemes are keyed by `DefId`.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating class predicates/class definition identity
toward `ClassId`, then thread table-backed pretty-printing to retire the
temporary display bridges.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the typed-identity migration by changing `Predicate` class
identity from a legacy `String` payload to `ClassId`. Added the temporary
legacy class registry bridge in `solveig-ast`, updated resolver-produced
class/superclass/instance predicates to register class IDs, and threaded
`ClassId` through signature/class kind inference, constraint entailment,
overlap checks, exhaustiveness substitution, driver typed-API pruning, and
class-elaboration dictionary synthesis. Existing string-keyed class
definition/runtime maps remain as compatibility boundaries and convert through
`class_display_name`. Added unit coverage for the legacy class bridge and for
checker superclass lookup by predicate class ID.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by carrying `ClassId` onto class definitions/imported class
metadata and then thread resolver-owned tables into pretty-printing so the
temporary display bridges can be retired.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the class-identity migration by adding `id: ClassId` to
`ClassDefinition` and preserving it through resolver class lowering and class
kind inference. Checker class metadata is now keyed by `ClassId` in
`TypeCheckEnv`/`TypeChecker`, superclass lookup and instance class lookup use
direct ID map access, synthetic dictionary predicates use `class_def.id`, and
typed import display maps now deduplicate imported class definitions by
`ClassId`. Prefix/display compatibility still converts through
`class_display_name` at current string-boundary code. Added checker unit
coverage proving `TypeCheckEnv::from_module` keys class definitions by
`ClassId`.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by threading resolver-owned class/type/constructor tables
into pretty-printing and then retiring temporary display bridges where table
lookup has replaced legacy registries.

### 2026-07-23 — B1 IN PROGRESS
Did: Added table-carrying support to resolved modules as the first
table-backed display step. `ResolvedModule` now carries `TyConTable`,
`CtorTable`, and `ClassTable`; those tables can store the existing legacy
high-bit IDs via `insert_with_id` while preserving dense `insert` behavior for
future table-owned IDs. Added `rebuild_identity_tables` /
`identity_tables_from_defs`, populated tables in resolver output, preserved
them through type checking, rebuilt them after class-elaboration dictionary
data synthesis, and rebuilt merged checked-module tables in the driver. Added
AST unit coverage proving module definitions rebuild table lookups for
`TyConId`, `CtorId`, and `ClassId`.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by moving pretty/display helpers to consume
`ResolvedModule` identity tables where available, then retire matching
temporary legacy display bridge lookups.

### 2026-07-23 — B1 IN PROGRESS
Did: Added table-aware pretty helpers in `solveig-ast`:
`PrettyTables`, `TypeExpr::pretty_with_tables`,
`Predicate::pretty_with_tables`, and `Scheme::pretty_with_tables`. These
helpers read type-constructor and class display names from `TyConTable` /
`ClassTable` first, falling back to the temporary legacy bridges only when a
referenced ID is not present in the provided tables. Switched
`checked_project_schemes` to merge checked modules and render schemes through
the merged identity tables, so the checker type-golden API now exercises
table-backed pretty-printing while preserving output. Added AST unit coverage
proving non-legacy `TyConId`/`ClassId` display comes from the identity tables.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by moving diagnostics/hole/exhaustiveness/class-elaboration
display paths to table-aware pretty/name lookup where the relevant
`ResolvedModule` tables are available, then delete the covered legacy bridge
lookups.

### 2026-07-23 — B1 IN PROGRESS
Did: Continued the table-backed display migration by carrying `TyConTable`,
`CtorTable`, and `ClassTable` through `TypeCheckEnv` / `TypeChecker` and
through typed import APIs as display metadata. Switched checker diagnostics for
annotations, type applications, non-function applications, subtype mismatches,
constructor forcing, unknown constructors/pattern constructors, overlapping
instances, unsatisfied constraints, superclass obligations, and instance method
expected schemes to table-aware type/predicate/scheme or name rendering. Typed
hole diagnostics now accept `PrettyTables` plus `CtorTable`, so expected types,
context bindings, and constructor-fill suggestions render from tables before
falling back to temporary bridges. Added focused unit coverage for
`TypeChecker` table-backed pretty rendering and hole diagnostic type/constructor
display.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 by migrating the remaining display paths in exhaustiveness
witness/scrutinee reporting and class-elaboration dictionary/superclass errors
to table-aware lookups, then audit and delete the covered legacy display bridge
fallbacks.

### 2026-07-23 — B1 IN PROGRESS
Did: Moved the remaining checker-owned display paths to table-backed lookup.
Exhaustiveness now receives `CtorTable` and `PrettyTables` from `TypeChecker`,
groups constructors by `TyConId` instead of display strings, renders missing
witness constructors through `CtorTable`, and renders non-exhaustive scrutinee
types through `TypeExpr::pretty_with_tables`. Class elaboration now builds
dictionary names/evidence keys and dictionary type lookups from module
`PrettyTables`, and its superclass/missing-evidence ICE messages render
predicates through table-aware pretty-printing. Added focused unit coverage for
non-legacy constructor witness display and class-elaboration mangling from
non-legacy type/class table IDs.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: none
Next: Continue B1 with a bridge-retirement audit: classify the remaining
`class_display_name` / `tycon_display_name` / `ctor_display_name` fallback
uses in driver/resolver/import pruning, kind-signature diagnostics, and the
explicit table-fallback helpers, then delete the covered temporary bridge
paths where tables are now always available.

### 2026-07-23 — B1 IN PROGRESS
Did: Retired the typed-import display bridge for type constructors and
constructors. `TypedModuleApi` now records the exported `TyConId` / `CtorId`
alongside each exported `DefId`, filtered imports preserve those IDs, and
`extend_display_maps` inserts imported kinds/types by the real table IDs
instead of rebuilding IDs from module-qualified legacy strings. Driver import
kind collection now asks the filtered typed API for the table-backed exported
type name, imported type-info merging no longer needs `ModuleTable` or
`defid_to_legacy_string`, and merged checked-module duplicate diagnostics use
the module identity tables for type/constructor names. Deleted the unused
`retain_only_local_symbols` bridge helper. Added resolver unit coverage proving
typed APIs export non-legacy table-backed type and constructor IDs.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test
--workspace=pass; cargo clippy --workspace=pass; git diff --check=pass
Deviations: `cargo check`, `cargo test`, and `cargo clippy` still report only
the existing advisory warnings in `solveig-lower`, `solveig-check`,
`solveig-vm`, and `solveig-resolve`.
Next: Continue B1 by migrating the remaining kind/signature string
environments and explicit table-fallback helpers in `solveig-check`, then
retire `defid_to_legacy_string` once resolver diagnostics can render
ambiguous-import candidates from structured module/table data.

### 2026-07-23 — B1 IN PROGRESS
Did: Migrated signature/class kind checking off display-name keyed
environments. `SignatureKindInferencer` and `ClassKindInferencer` now key
type-constructor kinds by `TyConId` and class parameter kinds by `ClassId`,
so signature, class, superclass, and instance predicate kind checks no longer
round-trip through `tycon_display_name` / `class_display_name`. Resolver
imports now carry ID-keyed tycon/class maps alongside the remaining raw string
type-constructor map needed by data-kind SCC inference; the driver populates
those ID maps from typed APIs. Trimmed the resolver data-kind return shape so
raw string kind state stays local to data resolution. Added focused checker
unit coverage for the new ID-keyed signature and class kind environments.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test
--workspace=pass; cargo clippy --workspace=pass; git diff --check=pass
Deviations: `cargo check`, `cargo test`, and `cargo clippy` still report only
the existing advisory warnings in `solveig-lower`, `solveig-check`,
`solveig-vm`, and `solveig-resolve`.
Next: Continue B1 by migrating raw data-kind dependency/inference away from
string type-constructor references, then collapse the remaining explicit
table-fallback helpers in checker display paths where tables are guaranteed.

### 2026-07-23 — B1 IN PROGRESS
Did: Migrated raw data-kind dependency analysis and inference from
display-name keyed type constructors to `TyConId`. `RawDataDef` and
`InferredDataDef` now carry the data type's `TyConId`, data-kind environments
are `HashMap<TyConId, Kind>`, dependency analysis follows `TypeExpr::TyCon`
IDs directly, and synthesized constructor result types are built as
`TypeExpr::TyCon(id)` instead of recreating type constructors from names.
Resolver raw data collection stamps each data declaration with its canonical
legacy bridge `TyConId`, resolver imports no longer carry the raw string
tycon-kind map, and the driver deleted the now-dead imported string-kind
collector. Added focused data-kind tests for ID-based dependency ordering and
imported ID-kind lookup.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test
--workspace=pass; cargo clippy --workspace=pass; git diff --check=pass
Deviations: `cargo check`, `cargo test`, and `cargo clippy` still report only
the existing advisory warnings in `solveig-lower`, `solveig-check`,
`solveig-vm`, and `solveig-resolve`.
Next: Continue B1 by collapsing the remaining explicit table-fallback helpers
in checker display paths where tables are guaranteed, then retire
`defid_to_legacy_string` once resolver diagnostics can render candidates from
structured module/table data.

### 2026-07-23 — B1 IN PROGRESS
Did: Collapsed checker table-backed display fallbacks where identity tables are
now guaranteed. Hole diagnostics, exhaustiveness witness/type rendering,
class-elaboration dictionary/name mangling, and typechecker class/constructor
diagnostics now require the relevant `CtorTable` / `TyConTable` /
`ClassTable` entry and report an ICE if the table is internally inconsistent,
instead of falling back to legacy display registries. Renamed the cleaned
exhaustiveness/hole helpers to table-name helpers and updated the
exhaustiveness unit fixture to build the identity tables it relies on.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test
--workspace=pass; cargo clippy --workspace=pass; git diff --check=pass
Deviations: `cargo check`, `cargo test`, and `cargo clippy` still report only
the existing advisory warnings in `solveig-lower`, `solveig-check`,
`solveig-vm`, and `solveig-resolve`.
Next: Continue B1 by retiring `defid_to_legacy_string` from resolver
diagnostics/name rendering, then do the final B1 audit to separate true B1
legacy display work from later lowering/VM identity cleanup.

### 2026-07-23 — B1 IN PROGRESS
Did: Retired resolver-owned `DefId` legacy rendering. `ModuleTable` now exposes
`def_path(DefId) -> DefPath`, and `DefPath::render(&Session)` renders
module-qualified definition names from structured module/name identity instead
of the deleted `defid_to_legacy_string` helper. Resolver diagnostics and
name-registration paths now call the renamed `qualified_def_name` helper, and
ambiguous-import candidate notes render through `ModuleTable::def_path`. Also
removed the final checker-side unknown-type-constructor diagnostic dependency
on `tycon_display_name` by using an ID-form fallback. Added resolver unit
coverage for `DefPath` rendering.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test
--workspace=pass; cargo clippy --workspace=pass; git diff --check=pass
Deviations: `cargo check`, `cargo test`, and `cargo clippy` still report only
the existing advisory warnings in `solveig-lower`, `solveig-check`,
`solveig-vm`, and `solveig-resolve`.
Next: Continue the final B1 audit by retiring/classifying the remaining AST
pretty fallback bridges (`class_display_name` / `tycon_display_name` /
`ctor_display_name`) and short-name `split` / `rsplit` helpers, while keeping
lowering/VM identity cleanup scoped to later B-phase tasks.

### 2026-07-23 — B1 IN PROGRESS
Did: Removed the remaining front-end dotted-name splitting from B1 display
paths. Core definitions and table entries now carry both full legacy names and
structured short display names: `DataDefinition`, `ConstructorDef`,
`ClassDefinition`, `ClassMethodDef`, and `TermDefinition` gained
`short_name`, and `TyConInfo` / `CtorInfo` / `ClassInfo` gained short-name
symbols. Resolver and data-kind inference thread source short names into those
structures; typed import filtering now uses method `DefId`s directly. AST
no-table pretty now renders ID fallback names, while table-backed pretty,
typed holes, exhaustiveness witnesses/open-primitive checks, and
class-elaboration method/function maps read table/core short names instead of
splitting qualified strings. The front-end audit for `split('.')`,
`rsplit('.')`, and `format!("{}.{}")` is now clean; the only remaining split
hit is in `solveig-vm/src/display.rs`, which belongs to B4 display identity
cleanup.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test
--workspace=pass; cargo clippy --workspace=pass; git diff --check=pass
Deviations: `cargo check`, `cargo test`, and `cargo clippy` still report only
the existing advisory warnings in `solveig-lower`, `solveig-check`,
`solveig-vm`, and `solveig-resolve`.
Next: Do the final B1 closure audit: confirm remaining `ctor_display_name`
uses in lowering/VM are fully B4-owned, then either close B1 or make one final
lowering-boundary cleanup if the audit finds true B1 identity debt.

### 2026-07-23 — B1 DONE
Did: Completed the B1 closure cleanup at the lowering/VM boundary. Runtime
constructor metadata now carries `CtorId`, full display name, short display
name, tag, and arity; `lower_module` populates those names from the module's
`CtorTable`. `IRProgram`, `CCProgram`, `BytecodeProgram`, VM dumps,
`DisplayValue`, and Bool-cache setup now read constructor display names from
that lowered metadata instead of calling the legacy `ctor_display_name`
registry or splitting qualified strings. The B1 audits are clean for
`defid_to_legacy_string`, front-end/lowering/VM dotted-name splitting,
string-typed evars/type variables in `solveig-check`, and runtime
`Vec<(String,u16,u16)>` constructor metadata. Remaining VM string searches for
`True`/`False` and nat/list/pair display are intentionally B4-owned.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test
--workspace=pass; cargo clippy --workspace=pass; git diff --check=pass
Deviations: see DECISIONS.md #14. Existing advisory warnings in
`solveig-lower`, `solveig-check`, `solveig-vm`, and `solveig-resolve` remain
unchanged.
Next: Start B2 stratified types: move constraints out of ordinary `Ty`
positions, introduce the forall-with-context representation, and replace the
current subtyping paths that skip `Qualified`.

### 2026-07-24 — B2 DONE
Did: Removed the core `TypeExpr::Qualified` variant and changed
`TypeExpr::TyForAll` to carry an n-ary binder group plus a predicate context.
`make_qualified` now builds the scheme-shaped `ForAll([], predicates, body)`
compatibility form, while `peel_scheme_like` is the single core decomposition
helper and `peel_qualified`/`peel_forall` are gone. Updated AST substitution,
pretty-printing, signature/data/class kind inference, checker context
application and well-formedness, holes, exhaustiveness, and class-elaboration
type walks for the grouped representation. Replaced subtype paths that skipped
qualified types: left forall/context instantiation now emits instantiated
predicates as wanteds, and right forall/context skolemization scopes
predicates as givens. Added checker golden coverage for passing `eq` to a
rank-2 constrained argument and a diagnostic golden that rejects passing
`eq` where the rank-2 argument lacks the `Eq` context.
Suites: cargo fmt --all=pass; cargo build --workspace=pass; cargo check
--workspace=pass; cargo test --test checker_type_golden=pass; cargo test
--test diagnostics_golden_runner=pass; cargo test --workspace=pass; cargo
clippy --workspace=pass; git diff --check=pass
Deviations: see DECISIONS.md #15. Existing advisory warnings in
`solveig-lower`, `solveig-check`, `solveig-vm`, and `solveig-resolve` remain
unchanged.
Next: Start B3 primitive types replace fake data.

### 2026-07-24 — B3 DONE
Did: Added compiler primitive identities for `Int`, `Float`, `Char`,
`String`, `IO`, and compiler-owned `Bool`/`True`/`False`. Shared identity-table
rebuild now installs primitive type constructors, rebuilds compiler Bool under
its fixed TyConId, and gives `True`/`False` fixed tags 0/1. The driver seeds
the `prelude.builtins` module API with compiler-owned exports before
resolution, while resolver type/constructor references map those `DefId`s to
fixed primitive IDs. Removed source-level `data Bool = True | False` and fake
`data Int = MkInt` from `prelude/builtins.sv`. Checker primitive helpers now
return fixed IDs directly; exhaustiveness treats only the primitive
`Int`/`Float`/`Char`/`String` TyConIds as open; lowering consumes constructor
tags from the rebuilt `CtorTable`. Added checker-type golden coverage that
mentions `Float`, `Char`, `String`, and `IO Int` before Phase D adds their
literal/runtime behavior.
Suites: cargo fmt=pass; cargo build=pass; cargo test --workspace=pass; cargo
clippy --workspace=pass; git diff --check=pass
Deviations: see DECISIONS.md #16. Existing advisory warnings in
`solveig-lower`, `solveig-check`, `solveig-vm`, and `solveig-resolve` remain
unchanged.
Next: Start B4 VM identity cleanup and Trap-to-RuntimeError work.

### 2026-07-24 — B4 DONE
Did: Moved runtime Bool discovery off constructor display names: VM
`BoolCache` now finds `True`/`False` by their fixed compiler `CtorId`s in
lowered constructor metadata. Added runtime constructor roles for known
prelude `List` and `Pair` constructors, populated by lowering from `CtorId`s,
and made display's list/pair pretty-printers use those roles rather than
short-name sniffing. Removed unused runtime `constructor_tag(name)` helpers
from lowered IR, closure IR, and bytecode programs. Changed VM execution to
return `Result<EvalResult, RuntimeError>`; `Instr::Trap` now returns a runtime
error instead of panicking, and the driver renders it as `runtime error: ...`.
Added VM unit coverage for trap errors, Bool lookup by ID despite renamed
display metadata, prelude list/pair display by ID, and non-prelude `MkPair`
not being tuple-printed merely by name.
Suites: cargo fmt=pass; cargo build --workspace=pass; cargo test
--workspace=pass; cargo clippy --workspace=pass; git diff --check=pass
Deviations: see DECISIONS.md #17. Existing advisory warnings in
`solveig-lower`, `solveig-check`, `solveig-vm`, and `solveig-resolve` remain
unchanged.
Next: Start B5 exhaustiveness on DataEnv and redundancy warnings.

### 2026-07-24 — B5 DONE
Did: Replaced exhaustiveness' constructor-type reverse engineering with a
typed-table `DataEnv` over `TyConTable`/`CtorTable`; constructor fields are now
instantiated from `DataDefinition.ty_params` and `CtorInfo.fields` at the
scrutinee type arguments. Added Maranget usefulness-based unreachable-pattern
warnings (`TC0017`, `Severity::Warning`) and threaded warning diagnostics
through type checking into the driver sink without failing warning-only
compiles. Added unit coverage for `Cons` field instantiation, duplicate-arm
warnings, wildcard-covered-arm warnings, and overlapping-but-useful arms, plus
a CLI integration warning case that still runs successfully.
Suites: cargo fmt=pass; cargo build --workspace=pass; cargo test
--test warning_runner=pass; cargo test --workspace=pass; cargo clippy
--workspace=pass; cargo clippy --workspace --all-targets=pass; git diff
--check=pass
Deviations: none. Existing advisory clippy warnings in `solveig-lower`,
`solveig-vm`, `solveig-check`, and `solveig-resolve` remain unchanged.
Next: Start B6 generic annotation mapping / retained typed trees / hover API.

### 2026-07-24 — B6 DONE
Did: Added generic consuming `map_anno` traversals for Solveig AST
expression, pattern, case-arm, term-definition, module, and instance nodes.
Replaced driver-specific checked-to-span erasure with the generic mapper.
`Compilation` now retains checked modules by `ModuleId` with file/source
artifacts after successful checking, clears stale artifacts before each
compile, and exposes `hover(file, offset) -> Option<String>` over retained
typed trees using merged pretty tables. Added a hover integration test over
the `smoke_arith` VM golden and removed the remaining Phase B dotted-string
split helpers in compiler-prelude resolver setup.
Suites: cargo fmt=pass; cargo build --workspace=pass; cargo test --test
hover_api=pass; cargo test --test checker_type_golden=pass; cargo test
--workspace=pass; cargo clippy --workspace=pass; cargo clippy --workspace
--all-targets=pass; git diff --check=pass; B exit greps=pass
Deviations: see DECISIONS.md #18. Existing advisory clippy warnings in
`solveig-lower`, `solveig-vm`, `solveig-check`, and `solveig-resolve` remain
unchanged.
Next: Start Phase C, C1 InstanceTable and entailment evidence.

### 2026-07-24 — C1 DONE
Did: Added core evidence IDs and trees (`EvVarId`, `InstanceId`, `Ev`) plus a
generic `InstanceTable` carrying instance head, context, class, defining
module, and methods. Resolver-stamped instance definitions now retain their
defining `ModuleId`, and checked instance definitions preserve it. Replaced
the checker's raw instance-vector wanted solver with THIH-style entailment
that returns `Ev::Var`, `Ev::Super`, or `Ev::Inst`, mints destination
`EvVarId`s for wanteds, records solved evidence in the checker, and reports
TC0013 unchanged for unsolved wanteds. Moved TC0014 overlap detection to
`InstanceTable::overlaps()` with true head unification. Added table-driven
unit coverage for nested instance evidence, superclass evidence, missing
instances, wanted destination recording, and overlap unification.
Suites: cargo fmt=pass; cargo build --workspace=pass; cargo test -p
solveig-check=pass; cargo test --workspace=pass; cargo clippy
--workspace=pass; cargo clippy --workspace --all-targets=pass; git diff
--check=pass; core linter=n/a until C4 introduces it
Deviations: none. Existing advisory clippy warnings in `solveig-lower`,
`solveig-vm`, `solveig-check`, and `solveig-resolve` remain unchanged.
Next: Start C2 checker evidence insertion: add `EvAbs`/`EvApp`,
placeholder evidence, and zonking of solved evidence into checked core.

### 2026-07-24 — C2 DONE
Did: Added explicit evidence nodes to core AST: `Ev::Placeholder`,
`TermExpr::EvAbs`, and `TermExpr::EvApp`, including annotation mapping,
hover traversal, and zonking. Scheme instantiation now wraps global
function/class-method references in `EvApp(..., Placeholder(evvar))` for each
instantiated predicate, and application inference does the same when peeling
qualified forall contexts. Checking against qualified expected types now
scopes predicate givens with fresh `EvVarId`s and wraps bodies in `EvAbs`;
the subsumption path snapshots newly emitted B2 context wanteds and wraps the
checked expression in placeholder evidence applications. `zonk_expr` now
replaces placeholders with C1 solver evidence and ICEs if an unsolved
placeholder survives after constraint solving. Kept the old `class_elab` and
lowering paths green for C2 by treating evidence nodes as a temporary C2/C3
bridge until C3 lowers dictionaries directly from `Ev`. Added focused checker
unit tests for `EvAbs` insertion, global instantiation placeholders,
subsumption-context placeholders, and placeholder zonking to solved `EvInst`.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo build
--workspace=pass; cargo test -p solveig-check
type_infer::entailment_tests=pass; cargo test --workspace=pass; cargo clippy
--workspace=pass; git diff --check=pass; core linter=n/a until C4 introduces
it
Deviations: none. Existing advisory clippy warnings in `solveig-lower`,
`solveig-vm`, `solveig-check`, and `solveig-resolve` remain unchanged.
Next: Start C3 dictionary desugaring in lowering and delete the old
`class_elab` rewrite machinery.

### 2026-07-24 — C3 DONE
Did: Moved typeclass runtime elaboration into `solveig-lower` via a new
`dicts.rs` layout pass. Lowering now synthesizes per-class runtime dictionary
constructors without fake user data definitions, registers per-instance
dictionary globals, lowers `EvAbs` to lambdas, `EvApp` to evidence
application or class-method projection, `Ev::Var` to bound dictionary vars,
`Ev::Inst` to instance-dictionary globals applied to sub-evidence, and
`Ev::Super` to dictionary field projection through single-arm `Case`.
Class-method calls now project from the supplied evidence dictionary rather
than calling synthesized selector globals. Instance definitions now carry
stable frontend-stamped `InstanceId`s plus retained context/superclass
evidence so merged lowering can compile dictionaries without a second
instance search. Deleted the old `solveig-check::inference::class_elab`
rewrite module and removed the driver dependency on it. Added
`CompileOptions`, a `--dump-evidence` CLI flag, evidence dump traversal, and a
focused lowerer test for class-method evidence projection.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test -p
solveig-lower
lowering::tests::class_method_evidence_application_lowers_to_dictionary_projection=pass;
cargo test --workspace=pass; cargo clippy --workspace=pass; git diff
--check=pass; `cargo run -- --project-root tests/golden/run/tc_classes
--entry main --dump-evidence`=pass
Deviations: see DECISIONS.md #19 and #20. Existing advisory clippy warnings in
`solveig-lower`, `solveig-vm`, `solveig-check`, and `solveig-resolve` remain
unchanged.
Next: Start C4 core linter + `--verify-core` in all suites.

### 2026-07-24 — C4 DONE
Did: Added `solveig-check::core_lint`, an ICE-style checked-core
well-formedness linter that verifies no unresolved existential types remain,
no `Ev::Placeholder` survives, `EvApp` dictionaries match the callee's
expected predicate context, `Ev::Inst` and `Ev::Super` evidence arities and
projections are valid, global variables and constructors exist in the retained
tables, and user-originated typed nodes/patterns carry nonempty spans. Wired a
`--verify-core` CLI flag through `CompileOptions`; test-support entry points
now enable it by default. The driver runs the linter per module immediately
after type checking and again on the merged checked module before lowering.
Added focused core-linter unit coverage for valid evidence applications,
predicate mismatches, surviving placeholders, and empty source spans, and made
the CLI diagnostics/warning runners pass `--verify-core`.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test -p
solveig-check core_lint=pass; cargo test --test golden_runner=pass; cargo
test --test diagnostics_golden_runner=pass; cargo test --test
warning_runner=pass; cargo test --workspace=pass; cargo clippy
--workspace=pass; git diff --check=pass
Deviations: see DECISIONS.md #21. Existing advisory clippy warnings in
`solveig-lower`, `solveig-vm`, `solveig-check`, and `solveig-resolve` remain
unchanged.
Next: Start C5 per-module checking confirmed; merge only at lowering.

### 2026-07-24 — C5 DONE
Did: Removed the remaining project-merge step from the frontend checking
helper. `check_project_modules` now stays strictly per-module: each module is
resolved and checked against its imported `TypedModuleApi`s, with C4 core
linting still run immediately after each module checks. `Compilation` now
retains per-module checked artifacts directly, checker API scheme collection
walks per-module checked outputs instead of a merged module, and the only
whole-program checked-core concatenation happens in the compile/lowering path
immediately before `lower_module`. The merged C4 core-lint pass moved with
that lowering boundary and renders diagnostics from the retained source
files. Added a CLI regression fixture proving an instance in an unimported
sibling module is not visible to constraint solving.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test --test
checker_type_golden=pass; cargo test --test golden_runner=pass; cargo test
--test hover_api=pass; cargo test --test diagnostics_golden_runner=pass; cargo
test --test warning_runner=pass; cargo test --workspace=pass; cargo clippy
--workspace=pass; git diff --check=pass
Deviations: none. Existing advisory clippy warnings in `solveig-lower`,
`solveig-vm`, `solveig-check`, and `solveig-resolve` remain unchanged.
Next: Decide whether to do optional C6 orphan warning/default methods now, or
move to Phase D.

### 2026-07-24 — C6 DONE
Did: Added C6's optional orphan-instance warning and class default methods.
Resolver output now stamps each instance with its source span plus the owning
modules of the referenced class and type head, and the checker emits TC0018 as
a warning when a local instance owns neither side. Class declarations now
accept explicit `default method args = body` entries; resolver stores resolved
default bodies on `ClassMethodDef`, the checker validates local defaults
against the class method scheme with the class predicate in scope, and omitted
instance methods are filled by rechecking the default at the specialized
instance method type. Added a warning integration fixture and a run golden
that proves an omitted method uses its default body.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; UPDATE_GOLDEN=1
cargo test --test golden_runner=pass; cargo test --test warning_runner=pass;
cargo test --test golden_runner=pass; cargo test --test
diagnostics_golden_runner=pass; cargo test --test checker_type_golden=pass;
cargo test -p solveig-check=pass; cargo test --workspace=pass; cargo clippy
--workspace=pass; git diff --check=pass
Deviations: see DECISIONS.md #22. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-vm`, `solveig-check`, and `solveig-resolve` remain
unchanged.
Next: Start Phase D with D1 builtins mechanism (`BuiltinId`, `CallBuiltin`,
`prelude.prim`).

### 2026-07-24 — D1 DONE
Did: Added the first compiler builtin path. `BuiltinId` and
`BuiltinDefinition` now travel with checked modules; the driver seeds an empty
compiler-owned `prelude.prim` module with `primAddInt : Int -> Int -> Int`;
the resolver/checker preserve builtin schemes without source bodies; lowering
synthesizes eta-expanded builtin globals; closure IR and bytecode carry
`CallBuiltin`; and the VM has a builtin registry plus dispatch for
`primAddInt`. Added a run golden that imports `prelude.prim`, partially
applies `primAddInt`, and returns `42`.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; UPDATE_GOLDEN=1
cargo test --test golden_runner=pass; cargo test --test golden_runner=pass;
cargo test --workspace=pass; cargo clippy --workspace=pass; cargo clippy
--workspace --all-targets=pass; git diff --check=pass
Deviations: see DECISIONS.md #23. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-vm`, `solveig-check`, and `solveig-resolve` remain
unchanged.
Next: Start D2 Float/Char/String literals and runtime value/heap support.

### 2026-07-24 — D2 DONE
Did: Added Float/Char/String literal support across lexer, parser, resolver,
checker, exhaustiveness, lowering, bytecode, and VM runtime. String literals
decode escapes into dedicated `StrLitId` payloads, lowering builds a
per-program string constant pool, bytecode loads strings via `PushStr`, and
the VM allocates immutable UTF-8 heap strings backed by a byte arena. Added
`Value::Float`/`Value::Char`, escaped structural display for chars/strings,
monomorphic literal typing for `Int`, `Float`, `Char`, and `String`, allowed
Char/String literal patterns as open primitive patterns, and rejected Float
literal patterns with `TC0020`. Added run goldens `smoke_float` and
`smoke_string_char`, plus diagnostic golden `float_pattern`.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo build
--workspace=pass; cargo test --test golden_runner=pass; cargo test --test
diagnostics_golden_runner=pass; cargo test --workspace=pass; cargo clippy
--workspace=pass; cargo clippy --workspace --all-targets=pass; git diff
--check=pass
Deviations: see DECISIONS.md #24. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-vm`, `solveig-check`, and `solveig-resolve` remain
unchanged.
Next: Start D3 primitive operation builtins and document Int/Float/String/Char
primitive semantics.

### 2026-07-24 — D3 DONE
Did: Replaced the D1 `primAddInt` probe with the D3 primitive builtin set in
`prelude.prim`: Int arithmetic/comparison/compare, Float arithmetic and
relational predicates, Int/Float/String/Char conversions, String length/append/
slice/index/equality/compare, and String/[Char] bridge operations. Added AST
identity constants for these builtins plus stable helper IDs for prelude
`Maybe`, `List`, and `Ordering` constructors. The VM builtin context now has
heap and constructor metadata so builtins can allocate real strings, lists,
`Maybe Char`, and `Ordering` values. Documented and implemented D3 semantics:
Int add/sub/mul/neg wrap; Int division/modulo trap on zero and wrap the
`i64::MIN / -1` edge; Float operations use `f64`/IEEE-754 behavior;
`floatToInt` truncates toward zero with Rust's saturating cast for
NaN/out-of-range values; string indexing/slicing use Unicode scalar values,
with slice bounds clamped and `stringCharAt` returning `Nothing` out of range.
Kept direct `BinOp`/`UnOp` execution working for D3 and aligned its Int
overflow/division behavior with the primitive builtins until D5 removes its
checker role. Replaced the old `builtin_prim_add` golden with
`builtin_primitives`, and added runtime fixtures/tests for primitive
division/modulo by zero plus surface division by zero.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test --test
golden_runner=pass; cargo test --test run_project_capture=pass; cargo test
--workspace=pass; cargo clippy --workspace --all-targets=pass; git diff
--check=pass
Deviations: see DECISIONS.md #25. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-check`, `solveig-vm` test code, and
`solveig-resolve` remain unchanged.
Next: Start D4 fixity declarations, operator lexing/parsing, and the operator
resolution pass.

### 2026-07-24 — D4 DONE
Did: Added symbolic operator lexing with maximal munch, fixity declarations,
operator signatures/definitions via parenthesized names, parenthesized
operator expressions, and flat `OpSeq` parsing. Added a syntax-side fixity
resolver following Haskell-style precedence/associativity rules, including
default `infixl 9`, special unary-minus precedence handling, same-precedence
conflict diagnostics, and unknown-operator diagnostics. Module APIs now export
fixities with terms, import filtering carries method/operator fixities, and
the resolver lowers resolved operator trees into core: old built-in arithmetic
and comparison still use the temporary `BinOp` bridge, `::` remains list-cons
syntax, and other symbolic operators lower to ordinary function application.
Added unit tests for fixity tree shapes and golden cases for declared
operators, default fixity, dot operators, parenthesized operator values, list
cons, fixity conflicts, and unknown operators.
Suites: cargo fmt=pass; cargo clippy --workspace --all-targets=pass; cargo
test --workspace=pass; git diff --check=pass
Deviations: see DECISIONS.md #26. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-check`, `solveig-vm` test code, and
`solveig-resolve` remain unchanged.
Next: Start D5 operator classes (`Eq`/`Ord`/`Num`) and remove hardcoded
operator typing.

### 2026-07-24 — D5 DONE
Did: Moved the legacy arithmetic/comparison spellings into the prelude as
ordinary typeclass methods. `Eq` now owns `(==)` and defaulted `(/=)`, `Ord`
owns `compare` plus defaulted relational operators, `Num` owns `+`, `-`, `*`,
and `negate`, and `Fractional` owns `/` with only the Float instance. Added
primitive-backed Eq/Ord/Num/Fractional instances for primitive types, structural
Eq/Ord instances for Unit/Bool/Maybe/List/Pair, and Int-only `div`/`mod`
prelude functions. Kept `eq`/`notEq` and `less`/`lessEq`/`greater`/`greaterEq`
as compatibility aliases. Removed the D4 bridge that lowered old operators to
source `BinOp`; resolver now treats symbolic operators as ordinary term
application except reserved list cons, and prefix `-` resolves through
`negate`. Deleted the source `SurfaceBinOp` and core
`TermExpr::BinaryOperator`/`UnaryOperator` nodes plus the checker's hardcoded
operator inference routines. Synced golden/example sources from Int `/` and
`%` to `div`/`mod`, migrated user Eq instances to `(==)`, adjusted hover
expectations for dictionary-elaborated operators, and added an
`operator_classes` runtime golden for Float operators, unary minus, Int
`div`/`mod`, and Char/String ordering.
Suites: cargo fmt --all=pass; cargo check=pass; cargo test
prelude_int_division_by_zero_reports_runtime_error=pass; cargo test
golden_run_cases=pass; cargo test checker_api_golden_types=pass; cargo test
golden_diagnostic_cases=pass; cargo test
hover_returns_checked_expression_types_after_run=pass; cargo test=pass; cargo
clippy --workspace --all-targets=pass; git diff --check=pass
Deviations: see DECISIONS.md #27. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-check`, `solveig-vm` test code, and
`solveig-resolve` remain unchanged.
Next: Start D6 monadic IO (`IO`, `pure`/`bind`, `printLine`/`readLine`, and
`perform main`).

### 2026-07-24 — D6 DONE
Did: Added `IO` primitive builtins (`pureIO`, `bindIO`, `printLine`,
`printStr`, `readLine`, `getArgs`) with driver schemes, inert VM IO-action
heap values, IO-main execution in the VM, and driver dispatch that performs
`main : IO _` while preserving value-display mode for non-IO mains. Added
stdin/args capture helpers, Prelude wrappers, `Functor`/`Applicative`/`Monad`
instances for `IO`, and `seqIO`/`mapIO_`. Added golden cases for hello-world
printing, stdin echo, computed output, `mapIO_`, and `getArgs`.
Suites: run=pass diag=pass unit=pass lint=n/a
Deviations: see DECISIONS.md #28
Next: D7 Show; principled display; delete sniffing heuristics.

### 2026-07-24 — D7 DONE
Did: Added `Show` with primitive and structural Prelude instances, plus a
public `appendString` helper for user-written `Show` instances. The driver now
synthesizes a checked `show main` wrapper for non-IO mains when `Show` evidence
is solvable, executes that wrapper, and uses the returned raw `String` as the
value-mode display. Removed VM display sniffing for Nat/List/Pair shapes so
fallback display is structural. Added a no-Show fallback golden and gave the
Sudoku result type an explicit `Show` instance.
Suites: run=pass diag=pass unit=pass lint=pass
Deviations: see DECISIONS.md #29. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-check`, `solveig-vm` test code, and
`solveig-resolve` remain unchanged.
Next: D8 Diagnostics index + README/docs sweep.

### 2026-07-24 — PRE-D8 IO PRACTICALITY DONE
Did: Owner approved a practical IO follow-up before D8. Added hardening
goldens for `printStr`/`seqIO`, `pureIO`, EOF `readLine`, and project-relative
`readFile`. Added `readFile`, `writeFile`, and `appendFile` as monadic text IO
builtins, with public Prelude wrappers. Reworked IO-main execution so the CLI
uses streaming process stdin/stdout and passes program args after `--`, while
the harness keeps deterministic captured stdin/stdout/args. Moved the old
`example_project` demo to `examples/smoke_suite`, added
`examples/quiz_game` using file IO, user prompts, printed scoring, generated
score files, and a local `State` monad, and updated tests/README references.
Aligned the stale VM display micro-test with D7's structural fallback display
contract.
Suites: cargo fmt --all=pass; cargo build --workspace=pass; cargo test
--test run_project_capture=pass; cargo test golden_run_cases=pass; cargo test
--workspace=pass; cargo clippy --workspace --all-targets=pass
Deviations: see DECISIONS.md #30. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-check`, `solveig-vm` test code, and
`solveig-resolve` remain unchanged.
Next: D8 Diagnostics index + README/docs sweep.

### 2026-07-24 — D8 DONE
Did: Added `docs/diagnostics.md` with the current diagnostic code index,
`docs/prelude.md` with Prelude signatures and focused examples, and
`docs/tutorial.md` as a separate language tutorial. Rewrote `README.md` around
current build/run commands, CLI args after `--`, project layout, language
features, Prelude/docs links, examples, pipeline, and current limitations.
Added a `string_plus_no_num` diagnostic golden that pins `"left" + "right"` as
`TC0013` with `Num String` in the message. Recorded the owner-approved future
`do`-notation direction: generic `Monad` desugaring with indentation-sensitive
blocks.
Suites: cargo build --workspace=pass; cargo test golden_diagnostic_cases=pass;
cargo test --workspace=pass; cargo clippy --workspace --all-targets=pass; git
diff --check=pass
Deviations: see DECISIONS.md #31. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-check`, `solveig-vm` test code, and
`solveig-resolve` remain unchanged.
Next: Phase E starts with E1 ANF closure IR + `anf_wf` linter.

### 2026-07-24 — D9 DONE
Did: Owner approved implementing the agreed post-D8 `do` notation before
Phase E. Added `do` and `<-` syntax, reused the existing indentation-sensitive
layout machinery for `do` blocks, represented do-statements in the surface AST,
and desugared them before typechecking into qualified
`prelude.typeclasses.bind`/`thenM` plus ordinary lambdas and lets. The first
version supports variable binds, `_` binds, local `let name = expr`
statements, and expression statements; pattern binds remain deferred. Added
IO, `Maybe`, and custom `State` golden coverage plus diagnostics for a final
bind statement and a missing `Monad Box` instance. Rewrote Prelude monadic
helpers, IO examples/tests, the quiz game, generic Monad smoke examples, docs,
README examples, and the VS Code grammar to use/highlight `do` where
appropriate. Low-level primitive wrappers, class method implementations, and
Applicative code that cannot assume `Monad` remain explicit.
Suites: cargo fmt --all=pass; cargo build --workspace=pass; cargo test
golden_run_cases=pass; cargo test golden_diagnostic_cases=pass; cargo test
--test run_project_capture=pass; cargo test --workspace=pass; cargo clippy
--workspace --all-targets=pass
Deviations: see DECISIONS.md #32. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-check`, `solveig-vm` test code, and
`solveig-resolve` remain unchanged.
Next: Phase E starts with E1 ANF closure IR + `anf_wf` linter.

### 2026-07-24 — PRE-E SCRY EXAMPLE DONE
Did: Owner asked for a complex interactive example project and approved the
mini-Prolog-like S-expression direction. Added `examples/scry`, a split-module
Scry rule engine with `scry.ast`, `scry.util`, `scry.parser`, `scry.solver`,
`scry.pretty`, and `main`. It loads `knowledge.scry`, parses facts/rules and
interactive queries, supports `and`/`or`, variables beginning with `?`,
recursive rules, freshened rule variables, and commands `:help`, `:rules`, and
`:quit`. Added `examples/scry/README.md`, `sample-input.txt`, root README and
tutorial pointers, and a `run_project_capture` regression that feeds the
sample session and checks recursive query output.
Suites: cargo fmt --all=pass; cargo build --workspace=pass; cargo test
--test run_project_capture=pass; cargo test --workspace=pass; cargo clippy
--workspace --all-targets=pass; git diff --check=pass
Deviations: see DECISIONS.md #33. Existing advisory clippy/rustc warnings in
`solveig-lower`, `solveig-check`, `solveig-vm` test code, and
`solveig-resolve` remain unchanged.
Next: Phase E starts with E1 ANF closure IR + `anf_wf` linter.

### 2026-07-28 — G1 DONE
Did: Replaced the process-global name/string registries with an explicit
`solveig_ast::ast::Names` table. The driver creates one `Names` per
compilation, resolver mutates it while allocating display names and string
literals, checker/core-lint/hover/evidence paths retain cloned views, and the
lowerer receives it explicitly. The VM no longer calls compiler name helpers:
bytecode carries string literal payloads for pattern matching, and runtime
builtins find Prelude data constructors through `CtorRuntimeRole` metadata.
Updated tests to build `Names` fixtures instead of minting IDs from hidden
global tables.
Suites: cargo fmt --all=pass; cargo fmt --all --check=pass; cargo
build --workspace=pass; cargo test --workspace=pass; cargo clippy
--workspace --all-targets=pass; rg -n "legacy_" crates tests examples=empty;
rg -n "OnceLock|static .*Mutex|Mutex<" crates=empty
Deviations: see DECISIONS.md #40. The packed `TyVarId` behavior is only
renamed in this task and remains scheduled for G2, as the phase plan requires.
Existing advisory clippy warnings in `solveig-lower`, `solveig-check`, and
`solveig-resolve` remain for G8's code-guide adoption pass.
Next: G2 `TyVarId` becomes a real identity.

### 2026-07-28 — G2 DONE
Did: Replaced packed/name-derived `TyVarId` construction with `Names`-backed
fresh IDs and type-variable display names. Added resolver type-variable scopes
for implicit scheme variables, explicit `forall` shadowing, data parameters,
class parameters, and instance heads/contexts. Changed data/class parameter
storage to carry `TyVarId` binders, removed the class-method quantifier de-dup
hack, and threaded updated `Names` out of type checking for hover/pretty
artifacts. Added regressions for long source type-variable names, nested
`forall` shadowing, class-method shadowed binders, and a source class fixture.
Suites: cargo fmt=pass; cargo test=pass; cargo test --workspace=pass;
rg -n "source_tyvar_id|SOURCE_TYVAR|encode_tyvar|decode_tyvar|make_var\\(|make_forall\\(|make_var_id\\(" crates tests -g '*.rs'=empty
Guide audit: clean
Type registry: updated `TyVarId` to opaque fresh identity with `Names`
display side table.
Deviations: see DECISIONS.md #41.
Next: G3 Driver returns diagnostics; Session outlives compilation.

### 2026-07-28 — G3 DONE
Did: Reworked the driver so `Compilation` owns its `Session`, `Names`, retained
check artifacts, and the latest `CheckResult`. Added typed `DriverError`
infrastructure failures, expressed compilation failures as returned diagnostics
plus a failure flag/message, and kept the run/capture helpers implemented on
top of the retained check result. Moved diagnostic rendering to the CLI
boundary, and changed the diagnostics golden runner to call the driver API and
render returned diagnostics with `render_diagnostics_no_color`.
Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=n/a. Ran `cargo fmt --check`, `cargo test --workspace`,
`cargo clippy --workspace --all-targets`, `git diff --check`, and the G3
acceptance greps for driver `Result<_, String>` and non-CLI
`emit_diagnostics`.
Guide audit: clean
Type registry: updated for `CheckResult` and finalized `DriverError`.
Deviations: see DECISIONS.md #42. Existing advisory clippy warnings in
`solveig-lower`, `solveig-check`, and `solveig-resolve` remain for G8.
Next: G4 Interner without `Box::leak`.

### 2026-07-28 — G4 DONE
Did: Removed the interner's `Box::leak` storage. `Interner` now owns interned
text in `Vec<String>` plus an owned lookup map, and `Session::str` returns a
`Ref<'_, str>` tied to the session borrow. Updated syntax, resolver, driver,
and tests that had assumed interned text was `&'static str`, keeping owned
`String` materialization at display/AST-storage boundaries. Added a 100k-symbol
interner test covering the retained owned-storage shape.
Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=n/a. Ran `cargo check --workspace`, `cargo test --workspace`,
`cargo clippy --workspace --all-targets`, `cargo fmt --check`,
`git diff --check`, and `rg -n "Box::leak" crates tests src examples -g
'*.rs'`=empty.
Guide audit: clean
Type registry: updated interned-string storage to session-owned text.
Deviations: see DECISIONS.md #43. Existing advisory clippy warnings in
`solveig-lower`, `solveig-check`, and `solveig-resolve` remain for G8.
Next: G5 No panics on user-triggerable conditions.

### 2026-07-28 — G5 DONE
Did: Added a `typed_hole` diagnostic golden proving the driver returns
structured `HOLE` diagnostics and refuses to lower incomplete programs. Added a
`cyclic_global` runtime fixture/regression and changed VM global thunk
evaluation to return `RuntimeError` with the global's name instead of panicking
on `GlobalSlot::Evaluating`. Audited lowering, closure lowering, bytecode
lowering, and VM invocation panic sites: remaining production panics in those
paths now start with `ICE:`, while the residual non-ICE panic grep hits are
inside `#[cfg(test)]` assertion branches.
Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=n/a. Ran `cargo test golden_diagnostic_cases`, `cargo test
cyclic_globals_report_runtime_error`, `cargo test --workspace`, `cargo
clippy --workspace --all-targets`, `cargo fmt --check`, `git diff --check`,
and `rg -n "unreachable!" crates -g '*.rs'`=empty.
Guide audit: clean
Type registry: unchanged
Deviations: see DECISIONS.md #44. Existing advisory clippy warnings in
`solveig-lower`, `solveig-check`, and `solveig-resolve` remain for G8.
Next: G6 Type deduplication (one pattern type) + TYPE_REGISTRY.md.

### 2026-07-28 — G6 DONE
Did: Added `solveig_lower::LowerPattern` and `LowerCaseArm<E>` as the single
lowered pattern/case-arm representation. `IRExpr::Case` and `CCExpr::Case`
now use the generic arm type with stage-specific bodies, closure lowering
clones patterns instead of translating them, and bytecode match tables store
`LowerPattern` directly while keeping `MatchArm` for targets and bind slots.
Deleted the duplicate IR, closure IR, and bytecode pattern enums and the
duplicate IR/closure case-arm structs.
Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=n/a. Ran `cargo check --workspace`, `cargo test --workspace`,
`cargo clippy --workspace --all-targets`, `cargo fmt --all --check`,
`git diff --check`, and the G6 duplicate-name greps over source/tests/docs.
Guide audit: clean. Existing advisory clippy warnings in `solveig-lower`,
`solveig-check`, and `solveig-resolve` remain for G8.
Type registry: updated `LowerPattern` and `LowerCaseArm<E>` as the blessed
lower-stage pattern and case-arm types.
Deviations: see DECISIONS.md #45.
Next: G7 File splits and module hygiene.

### 2026-07-28 — G7 DONE
Did: Split the oversized compiler/VM files into shallow concept modules:
`solveig-ast::ast` now has IDs, names, types, kinds, terms, tables, schemes,
pretty, instances, and tests modules; driver compilation is split into API,
pipeline, builtins, show-entry, hover, and evidence-dump modules; the VM is
`vm/mod.rs` plus call, dispatch, GC, IO, and tests; project resolution is split
into module API, import expansion, graph/order, API construction, and tests;
exhaustiveness is split into env, matrix, witness, and tests; parser is split
into shared facade helpers plus module/import, declaration, name-path, type,
pattern, and expression parsing. Deleted `base/src/utils/` by moving
diagnostics to `solveig_base::diagnostics`, deleted the empty
`inference/class_elab/` directory, fixed `SufraceConstructor` to
`SurfaceConstructor`, removed stale `slab` deps and stale `solveig-check`
`petgraph` deps, kept `petgraph` only for `solveig-resolve`, and deleted the
`TypeExpr = Ty` alias with a repository-wide move to the blessed `Ty` spelling.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo clippy
--workspace --all-targets -- -D warnings=pass; cargo test --workspace=pass.
G7 acceptance checks: split target files are all under 700 lines; rg for
`TypeExpr`, `SufraceConstructor`, `solveig_base::utils`, `slab`, and
`class_elab` in `crates/`/Cargo manifests is empty; `cargo tree -i slab`
reports no package; `cargo tree -i petgraph` shows only `solveig-resolve`.
Guide audit: clean. Clippy clean required making one internal subtype helper
private, naming the data-definition return tuple, and leaving a narrow
`too_many_arguments` allow on the resolver signature pass to keep G7
mechanical.
Type registry: removed the `TypeExpr` alias warning; checked/core type is
only `Ty`.
Deviations: see DECISIONS.md #46.
Next: G8 Code guide adoption.

### 2026-07-28 — G8 DONE
Did: Added workspace clippy lint policy from CODE_GUIDE.md and opted every
package into workspace lints. Added `rustc-hash` as a workspace dependency,
re-exported `FxHashMap`/`FxHashSet` from `solveig-base`, and moved compiler
hot-path maps/sets in interner, AST tables, resolver/project APIs, checker
state, lowering, driver state, and VM lookup tables to the shared Fx
collections while keeping `BTreeMap`/`BTreeSet` where ordered output matters.
Added module-level `//!` headers to crate roots and standalone non-trivial
modules, added public boundary docs on crate exports/report APIs, and added or
tightened theory citations for DK subtyping/instantiation, THIH entailment,
Maranget usefulness, Haskell 2010 fixity resolution, and do desugaring. Fixed
all warnings exposed by the new guide lints across library and test targets.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo clippy
--workspace --all-targets -- -D warnings=pass; cargo test --workspace=pass.
G8 acceptance checks: include-aware `//!` audit over standalone modules
>=100 lines is empty; every crate `lib.rs` has a crate header; `rg -n
"\bHashMap\b|\bHashSet\b|std::collections::.*FxHash" crates -g '*.rs'` is
empty.
Guide audit: clean.
Type registry: unchanged.
Deviations: see DECISIONS.md #47.
Next: G9 Prelude caching.

### 2026-07-28 — G9 DONE
Did: Added a per-`Compilation` `PreludeCache` for compiler-owned Prelude
modules. The driver now reuses cached virtual Prelude `ModuleFile`s to avoid
adding another `<compiler-prelude>` file set, restores the post-Prelude
`Names`/builtin API baseline, seeds cached Prelude APIs/typed APIs/checked
modules into `FrontendState`, and skips checked Prelude modules when the
current `ModuleTable` keeps the cached `ModuleId`s valid. A `verify_core=true`
check only reuses a cache built with core verification; otherwise Prelude is
rebuilt and the cache is refreshed. Added a regression proving repeated checks
on one `Compilation` do not add duplicate virtual Prelude files.
Measurements: baseline `cargo test --workspace` real 24.91s; after warm
`cargo test --workspace` real 24.59s. Baseline 50 single-file checks on
`tests/golden/run/smoke_arith`: 7714ms; after: 783ms.
Suites: cargo fmt --all=pass; cargo check --workspace=pass; cargo test
repeated_checks_reuse_compiler_prelude_cache=pass; cargo test
--workspace=pass; cargo clippy --workspace --all-targets -- -D warnings=pass;
cargo fmt --all --check=pass; git diff --check=pass; `rg -n
"OnceLock|static mut|Box::leak|legacy_" crates -g '*.rs'`=empty.
Guide audit: clean.
Type registry: added `PreludeCache` as the per-Compilation compiler Prelude
snapshot.
Deviations: see DECISIONS.md #48.
Next: H1 Virtual file system / overlays in the driver.

### 2026-07-28 — v3 PLAN REVISION (owner + reviewer, no code changed)
Did: Phase G was reviewed and verified independently (globals gone, TyVarId
identity real, no Box::leak, zero non-ICE panics outside tests, Fx adoption
complete, driver returns diagnostics, clippy policy enforced). The plan was
then revised: Phase K cancelled, Phase H redefined around a lossless CST and
expanded to cover highlighting and formatting, Phase I redefined around one
continuation stack and a generational GC, and Phases M, N, P and O added.
See DECISIONS.md #49–#54 for the full set of revisions and their reasons.
Suites: not run (no code changed in this session).
Guide audit: n/a. Type registry: n/a.
Deviations: n/a.
Next: **M1**, not H1. Phase M is a hard gate before Phase H — it fixes a live
IO/GC bug. The previous session's "Next: H1" line is superseded.

### 2026-07-28 — M1 DONE
Did: Split the remaining oversized Phase G leftover files without changing
behavior: `solveig-vm::bytecode` now has small facade/lower/dump fragments;
`type_infer::constraints` keeps production code in the main file and includes
its moved entailment tests from `constraints_tests.rs`; and driver
`compile::pipeline` is a short orchestration facade with frontend-state and
merge helpers in `compile/pipeline/`. Replaced the final
`Result<Kind, String>` in `inference_ctx.rs` with the existing typed
`KindError`. Removed only the genuinely empty stray `compile/` and `resolve/`
directories. Kept root `src/main.rs` intact per the owner correction recorded
in DECISIONS.md #56.
Suites: cargo build --workspace=pass; cargo test --workspace=pass; cargo fmt
--all --check=pass; cargo clippy --workspace --all-targets -- -D warnings=pass;
git diff --check=pass; cargo run -- --project-root examples/smoke_suite=pass.
M1 acceptance checks: split target files are all under 700 lines; broad
line-count scan has only the already-exempt `core_lint.rs`; grep for
`Result<_, String>` in `crates/` is empty; `compile/` and `resolve/` no longer
exist; `src/main.rs` remains unchanged at 48 lines.
Guide audit: clean.
Type registry: unchanged.
Deviations: see DECISIONS.md #56; M1 cleanup shape recorded in #57.
Next: M2 GC root audit + SOLVEIG_GC_STRESS + the failing IO/GC test.

### 2026-07-28 — M2 DONE
Did: Added `SOLVEIG_GC_STRESS=1` and `SOLVEIG_GC_THRESHOLD=<n>` heap
configuration. Introduced `Roots` in `solveig-vm::vm::gc` as the collector's
single root enumeration, documented the root set in the module header, and
added a debug-only post-sweep walk that verifies all rooted/reachable objects
still exist. Added `Vm::temporary_roots` and used it for heap callees and the
recursive IO locals (`action`, `continuation`, `next`) that can otherwise be
held only on the Rust stack across allocation. Added the ignored
`io_bind_chain_allocates_under_gc_stress` integration reproducer: a temporary
Solveig program with 200,000 IO binds, supplied stdin, string append and
printing.
Observed before runtime changes: the ignored reproducer failed with child
SIGABRT/native stack overflow; see DECISIONS.md #58. Observed during stress
implementation: a small IO golden hit a dangling heap reference before the
temporary IO roots were added; see DECISIONS.md #59. After M2, the reproducer
still fails with native stack overflow, which is the M3 target.
Suites: cargo build --workspace=pass; cargo test --workspace=pass; cargo fmt
--all --check=pass; cargo clippy --workspace --all-targets -- -D warnings=pass;
git diff --check=pass; SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm --lib=pass;
SOLVEIG_GC_THRESHOLD=1 cargo test -p solveig-vm --lib
gc_preserves_list_across_build_and_fold=pass. Explicit ignored reproducer:
expected fail until M3, with native stack overflow.
Guide audit: clean.
Type registry: unchanged; `Roots` was already the registered runtime root
enumeration.
Deviations: see DECISIONS.md #58 and #59.
Next: M3 Trampolined IO machine (constant native stack).

### 2026-07-28 — M3 DONE
Did: Replaced recursive `Vm::perform_io` with a VM-owned IO machine:
`io_current: Option<Value>` plus `io_stack: Vec<IoFrame>`. `Pure` and primitive
results resume one waiting `Bind` frame at a time; `Bind` pushes a rooted
continuation frame and advances to the nested action. Added `io_current` and
`io_stack` to `Roots` and its debug reachability walk, while keeping
`temporary_roots` for heap callees and `getArgs` allocations. Added the
`io_million_bind_loop` golden fixture and a small-stack integration regression
that runs one million IO steps on a 2 MiB native stack. Unignored the M2
IO/GC stress reproducer and tuned its active step count to 10,000 so the
forced-GC test remains part of the normal suite; see DECISIONS.md #60.
Suites: cargo fmt --all=pass; cargo test --test run_project_capture
million_step_io_loop_runs_on_small_native_stack -- --nocapture=pass; cargo
test --test run_project_capture io_bind_chain_allocates_under_gc_stress --
--nocapture=pass; cargo test --test golden_runner golden_run_cases --
--nocapture=pass; SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm --lib=pass;
cargo build --workspace=pass; cargo test --workspace=pass; cargo fmt --all
--check=pass; cargo clippy --workspace --all-targets -- -D warnings=pass;
git diff --check=pass.
M3 acceptance checks: old native recursion removed from IO execution; the M2
stress reproducer now passes under stress mode; one million IO binds run on a
small native stack; existing IO golden outputs stayed byte-identical, with only
the new M3 golden fixture added.
Guide audit: clean.
Type registry: clarified the existing `IoFrame` and `Roots` runtime rows.
Deviations: see DECISIONS.md #60.
Next: H1 Trivia-aware lexer (comments, blank runs, synthetic layout tokens).

### 2026-07-28 — H1 DONE
Did: Made the lexer lossless for Phase H by retaining whitespace, newline
runs, line comments and nested block comments as trivia tokens. `PosToken` now
records whether a token is synthetic, and `source_text` returns empty text for
zero-width virtual layout tokens so reconstruction can skip them. Existing
layout insertion now preserves trivia while computing virtual `VOpen`,
`VClose`, and `VSemi` from significant tokens. The current parser keeps its
old behavior through a significant-token view until H2 changes the parser
output path. Added lexer tests for trivia preservation, nested block comments,
synthetic layout tokens, parser-token filtering, and byte-for-byte
reconstruction over every `.sv` file in the repository.
Suites: cargo test -p solveig-syntax --lib -- --nocapture=pass; cargo test
--test golden_runner golden_run_cases -- --nocapture=pass; cargo test --test
diagnostics_golden_runner golden_diagnostic_cases -- --nocapture=pass; cargo
build --workspace=pass; cargo test --workspace=pass; SOLVEIG_GC_STRESS=1
cargo test -p solveig-vm --lib=pass; cargo fmt --all --check=pass; cargo
clippy --workspace --all-targets -- -D warnings=pass; git diff --check=pass.
H1 acceptance checks: every repository `.sv` file round-trips by concatenating
non-synthetic token source text; comments and whitespace are tokens; blank-line
runs are represented by newline trivia spans; layout tokens are zero-width and
synthetic; golden run and diagnostic output stayed byte-identical.
Guide audit: clean.
Type registry: clarified `Token` vs `PosToken` in the Phase H syntax-tree
rows.
Deviations: see DECISIONS.md #61.
Next: H2 Event-emitting parser (StartNode/Token/FinishNode/Error).

### 2026-07-28 — H2 DONE
Did: Added the hand-written `SyntaxKind` vocabulary and `Event` stream used by
Phase H's parser/CST path. `ParsedModule` now carries the full H1 token stream
and the parser event stream while preserving the owned surface AST path until
H3/H4. The parser now walks full token streams, skips trivia only for parsing
decisions, emits every token index exactly once, rolls event output back with
speculative parser checkpoints, and wraps top-level recovery in
`SyntaxKind::Error` nodes containing the parse diagnostic event plus recovered
tokens. Added syntax tests for balanced parser events, recovery diagnostics,
and event coverage over every repository `.sv` source.
Suites: cargo test -p solveig-syntax --lib -- --nocapture=pass; cargo test
--test golden_runner golden_run_cases -- --nocapture=pass; cargo test --test
diagnostics_golden_runner golden_diagnostic_cases -- --nocapture=pass; cargo
build --workspace=pass; cargo test --workspace=pass; SOLVEIG_GC_STRESS=1
cargo test -p solveig-vm --lib=pass; cargo fmt --all --check=pass; cargo
clippy --workspace --all-targets -- -D warnings=pass; git diff --check=pass.
H2 acceptance checks: event streams begin with `Module`, are balanced, include
diagnostics under `Error` recovery nodes, and emit every token in the full H1
stream exactly once; golden run and diagnostic output stayed byte-identical.
Guide audit: clean.
Type registry: clarified the `Event` and `SyntaxKind` syntax-tree rows.
Deviations: see DECISIONS.md #62.
Next: H3 The CST (hand-rolled; navigation; text reconstruction).

### 2026-07-28 — H3 DONE
Did: Added `solveig-syntax::cst`, a hand-rolled concrete syntax tree built
from H2 parser events. The CST uses an owned arena with `CstId` node ids,
`TokenId` token ids, ordered `NodeOrToken` child edges, node parent links,
token parent links, spans, attached parse diagnostics, `node_at_offset`,
`token_at_offset`, child iteration, and source reconstruction by walking the
tree. `ParsedModule` now retains the CST beside the temporary H2 tokens/events
and the existing surface AST output so H4 can lower from the CST without
touching downstream phases early. Added CST tests for navigation, trivia token
lookup, parent-link consistency, recovered error diagnostics, and byte-for-byte
round-trip reconstruction over every repository `.sv` source, including
diagnostic fixtures.
Suites: cargo test -p solveig-syntax --lib -- --nocapture=pass; cargo test
--test golden_runner golden_run_cases -- --nocapture=pass; cargo test --test
diagnostics_golden_runner golden_diagnostic_cases -- --nocapture=pass; cargo
build --workspace=pass; cargo test --workspace=pass; SOLVEIG_GC_STRESS=1
cargo test -p solveig-vm --lib=pass; cargo fmt --all --check=pass; cargo
clippy --workspace --all-targets -- -D warnings=pass; git diff --check=pass.
H3 acceptance checks: `SyntaxTree::reconstruct_text` equals the source for
every repository `.sv` file; synthetic layout tokens remain in structure but
emit no text; parent links and offset navigation are covered by unit tests;
golden run and diagnostic output stayed byte-identical.
Guide audit: clean.
Type registry: added/clarified `SyntaxTree`, `SyntaxNode`, `NodeOrToken`,
`CstId`, and `TokenId` rows.
Deviations: see DECISIONS.md #63.
Next: H4 CST -> AST lowering (AST stays owned; nodes carry CstId).

### 2026-07-28 — H4 DONE
Did: Removed the temporary H2/H3 `ParsedModule` token/event fields; public
parsing now builds a `SyntaxTree` first, then lowers the owned surface AST by
replaying parser semantic actions over CST tokens. Added `CstId` metadata to
`Spanned<T>` and explicit `cst_id` fields on unwrapped surface AST structs;
preserved metadata through fixity resolution and do-notation desugaring; split
parser list-syntax constructors into `parser/lists.rs` to keep file sizes
within guide limits.
Suites: cargo test -p solveig-syntax=pass; cargo test --workspace=pass; cargo
fmt --all=pass; cargo clippy --workspace --all-targets -- -D warnings=pass.
H4 acceptance checks: public parser output is CST plus owned AST, every surface
AST node carries a `CstId`, H2 token/event duplication is removed from
`ParsedModule`, repository CST round-trip tests pass, and golden run/diagnostic
output stayed byte-identical.
Guide audit: clean.
Type registry: updated: `Spanned<T>` records surface AST origin metadata.
Deviations: see DECISIONS.md #64.
Next: H5 CST goldens.

### 2026-07-28 — H5 DONE
Did: Added a `tests/golden/cst/` suite with a CST golden runner that dumps
syntax nodes, spans, trivia, synthetic layout tokens, source text, and parse
diagnostics. Seeded seven fixtures covering do-layout, operator sequences
before fixity resolution, nested case patterns, class/instance bodies, missing
`=`, unclosed parentheses, and a garbage token mid-definition.
Suites: cargo test --test cst_golden_runner=pass; cargo test --workspace=pass;
cargo fmt --all=pass; cargo clippy --workspace --all-targets -- -D
warnings=pass; git diff --check=pass.
H5 acceptance checks: readable CST dumps exist under `tests/golden/cst/` for
all required subtle/recovery cases and are enforced by CI-style golden tests.
Guide audit: clean.
Type registry: unchanged.
Deviations: none.
Next: H6 Type aliases.

### 2026-07-28 — H6 DONE
Did: Added Haskell-style `type Name a b = Ty` declarations to the lossless
lexer/parser/CST path and the owned surface AST. Module APIs now expose type
alias names separately from data type constructors, while typed module APIs
export resolved `TypeAlias` bodies for importers. The resolver expands aliases
before the checker sees them, requires exact full application, substitutes
resolved alias parameters, supports nested aliases and constrained aliases,
and reports dedicated diagnostics for too many arguments, partial application,
and cyclic aliases. Added run, diagnostic, and CST goldens for the feature,
including an imported-alias path through typed module APIs.
Suites: run=pass (`cargo test --test golden_runner golden_run_cases`);
diag=pass (`cargo test --test diagnostics_golden_runner golden_diagnostic_cases`);
unit=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --all
--check`; `cargo clippy --workspace --all-targets -- -D warnings`);
core-lint=pass (workspace golden checks with verify-core); gc-stress=n/a;
cst-roundtrip=pass (`cargo test --test cst_golden_runner golden_cst_cases`);
`git diff --check`=pass.
H6 acceptance checks: local and imported aliases in signatures, nested aliases,
and aliases of constrained types are covered by `tests/golden/run/type_aliases`;
alias arity, partial application, and cyclic alias errors are covered by
diagnostic goldens; a new CST golden locks the `TypeAliasDef` shape.
Guide audit: clean.
Type registry: updated: surface alias declaration row and resolved
`TypeAlias` row clarified.
Deviations: see DECISIONS.md #65.
Next: H7 Doc comments.

### 2026-07-28 — H7 DONE
Did: Added Haskell-style doc comments to the CST-backed surface path. `-- |`
leading blocks and same-line `-- ^` trailing comments remain ordinary CST
trivia, then lower into owned `DocComment` payloads on top-level declarations,
data constructors, and class methods. Module APIs and typed module APIs now
carry `DefId`-keyed docs through filtered imports, including the existing rule
that selecting a class imports its method terms. Added a public driver helper
for checked project docs, resolver API coverage for cross-module filtered
imports, an end-to-end fixture, and a CST golden for doc-comment trivia.
Suites: run=pass (`cargo test --test golden_runner golden_run_cases`);
diag=pass (`cargo test --test diagnostics_golden_runner golden_diagnostic_cases`);
unit=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt`;
`cargo clippy --workspace --all-targets -- -D warnings`); core-lint=pass
(workspace golden checks with verify-core); gc-stress=n/a; cst-roundtrip=pass
(`cargo test --test cst_golden_runner golden_cst_cases`); `git diff
--check`=pass.
H7 acceptance checks: doc comments on a definition, trailing definition,
data constructor, class, and class method are retained; filtered imports keep
docs reachable across module boundaries; CST goldens retain comments as
trivia.
Guide audit: clean.
Type registry: updated: `DocComment` is the surface/API doc-comment payload.
Deviations: see DECISIONS.md #66.
Next: H8 Operator sections and backticks with fixity.

### 2026-07-28 — H8 DONE
Did: Added operator sections and backticked value infix syntax to the
lossless lexer/parser/CST path and owned surface AST. Symbolic and backticked
operators now share the existing fixity resolver path, while sections lower in
the resolver to one-argument lambdas after operator validation. `(- e)` remains
unary negation, not a section; the Prelude now exposes `subtract` so
`(subtract e)` is the section-friendly subtract form. Added backticked
constructor patterns where applicable, without introducing constructor
operator fixity. Updated the README, tutorial, and Prelude docs, plus run and
CST goldens covering sections, backticks, named fixity, patterns, and unary
minus.
Suites: run=pass (`cargo test --test golden_runner golden_run_cases`);
diag=pass (covered by `cargo test --workspace`); unit=pass (`cargo test
--workspace`); fmt+clippy=pass (`cargo fmt --all --check`; `cargo clippy
--workspace --all-targets -- -D warnings`); core-lint=pass (workspace golden
checks with verify-core); gc-stress=n/a; cst-roundtrip=pass (`cargo test
--test cst_golden_runner golden_cst_cases`); `git diff --check`=pass.
H8 acceptance checks: `(+ 1)`, `(1 +)`, `(subtract 1)`, symbolic fixity, and
backticked value fixity are covered by run goldens; `(- 1)` is covered as
unary negation; a backticked constructor pattern is covered where applicable;
and the CST golden locks `OperatorSection` and `BacktickOperator` nodes.
Guide audit: clean; parser/resolver files remain under the 700-line hard
limit.
Type registry: updated: `SurfaceExpr` now records operator-section surface
sugar and backticked infix reuse of the existing operator payload.
Deviations: see DECISIONS.md #67.
Next: H9 Virtual file system / overlays.

### 2026-07-28 — H9 DONE
Did: Added a compilation-owned `SourceProvider` for driver project loading.
The provider reads disk by default, lets `Compilation::set_overlay` shadow a
project path with editor text, and lets `Compilation::clear_overlay` reveal
disk again. Entry discovery and imported-module discovery now ask the provider
whether a path has source, so unsaved buffers can supply `src/main.sv` or a
new imported module with no backing file. Overlay changes clear retained
checked artifacts while keeping the compiler Prelude cache reusable when its
module ids still match. Added focused public-API tests in
`tests/source_overlays.rs`.
Suites: build=pass (`cargo build --workspace`); run/diag/unit/core-lint/CST
roundtrip=pass (`cargo test --workspace`); overlay acceptance=pass (`cargo
test --test source_overlays`); fmt+clippy=pass (`cargo fmt --all --check`;
`cargo clippy --workspace --all-targets -- -D warnings`); gc-stress=pass
(`env SOLVEIG_GC_STRESS=1 cargo test --workspace -p solveig-vm --lib`); `git
diff --check`=pass.
H9 acceptance checks: module existing only as an overlay is importable;
clearing an overlay reverts to the disk file; an overlay can supply
`src/main.sv` when no disk file exists.
Guide audit: clean; changed files remain under guide line limits.
Type registry: updated: `SourceProvider` is the driver-stage source input
abstraction for disk plus overlays.
Deviations: see DECISIONS.md #68.
Next: H10 Positions + UTF-8/UTF-16 encoding negotiation.

### 2026-07-28 — H10 DONE
Did: Added `PositionEncoding` (`Utf8`, `Utf16`) and `SourcePosition` to
`solveig-base`, re-exported them from the crate surface, and added
`SourceMap::position(file, offset, encoding)` plus the inverse
`SourceMap::offset(file, position, encoding)`. Existing `line_col` behavior
is unchanged for current diagnostic/reporting code. UTF-8 positions count
bytes; UTF-16 positions count code units with UTF-16 as the default. Line and
character inputs clamp to file/line bounds, and CRLF interiors collapse to the
end of the previous line so the future LSP boundary remains line-ending
agnostic. Added unit coverage for ASCII, 2-byte `é`, 3-byte `中`, 4-byte
`🎉`, EOL/EOF, empty files, no trailing newline, CRLF, and round-trips over
all character-boundary offsets in a mixed fixture.
Suites: build=pass (`cargo build --workspace`); run/diag/unit/core-lint/CST
roundtrip=pass (`cargo test --workspace`); focused base=pass (`cargo test -p
solveig-base --lib`); fmt+clippy=pass (`cargo fmt --all --check`; `cargo
clippy --workspace --all-targets -- -D warnings`); gc-stress=pass (`env
SOLVEIG_GC_STRESS=1 cargo test --workspace -p solveig-vm --lib`); `git diff
--check`=pass.
H10 acceptance checks: both encodings are supported through one `SourceMap`
path; ASCII and multi-byte Unicode offsets differ as expected; EOL/EOF,
empty/no-trailing-newline, and CRLF cases are covered; character-boundary
offsets round-trip for both encodings.
Guide audit: clean; `source.rs` remains under the 500-line soft target.
Type registry: updated: `SourcePosition` and `PositionEncoding` are the
source/LSP boundary types; future `lsp_types::Position` remains a protocol DTO
only.
Deviations: see DECISIONS.md #69.
Next: H11 Checking granularity and single-file mode.

### 2026-07-28 — H11 DONE
Did: Added a per-`Compilation` `IncrementalCache` for user modules. The driver
now fingerprints loaded module source text, retains checked user-module
APIs/typed APIs/checked artifacts, computes changed modules plus transitive
dependents from the current import graph, and seeds reusable modules into the
same frontend maps used by Prelude caching so `check_all` skips them. The
public `CheckResult` now records freshly checked and reused module names for
editor-facing tests. Added `Compilation::for_source_file`, which walks upward
for a project marker (`src/main.sv`) and otherwise checks the opened `.sv` as
a one-module project. Split a frontend helper to keep changed production files
under the guide hard limit.
Measurement: focused 2000-line fixture with repeated `main.sv` edits measured
38ms p95 (`cargo test --test checking_granularity
measured_2000_line_project_recheck_keeps_dirty_set_small -- --nocapture`).
Suites: build=pass (`cargo build --workspace`); run/diag/unit/core-lint/CST
roundtrip=pass (`cargo test --workspace`); H11 focused=pass (`cargo test
--test checking_granularity -- --nocapture`); fmt+clippy=pass (`cargo fmt
--all --check`; `cargo clippy --workspace --all-targets -- -D warnings`);
gc-stress=pass (`env SOLVEIG_GC_STRESS=1 cargo test --workspace -p
solveig-vm --lib`); `git diff --check`=pass.
H11 acceptance checks: leaf `main.sv` edit rechecks only `main` and reuses its
dependencies; editing `c.sv` rechecks `c`, dependent `a`, and dependent
`main` while reusing unrelated `b`; two independent broken modules both
produce diagnostics; `for_source_file` walks up to a project marker; a bare
`.sv` file with no marker checks as one module.
Guide audit: clean; changed production files remain below the 700-line hard
limit.
Type registry: updated: `IncrementalCache` is the driver-stage user-module
checked-artifact cache.
Deviations: see DECISIONS.md #70.
Next: H12 `solveig-lsp`: lifecycle and diagnostics.

### 2026-07-29 — H12 DONE
Did: Added the `solveig-lsp` crate on `tower-lsp`, wired the root CLI
subcommand `solveig lsp`, and implemented initialize/initialized/shutdown plus
full-sync `didOpen`/`didChange`/`didSave`/`didClose`/watched-file handling.
The server keeps one `Compilation` per workspace root behind an async mutex,
feeds editor text through the H9 overlays, negotiates UTF-8/UTF-16 positions,
debounces checks by 150ms, aborts superseded checks, suppresses stale
publications, catches check panics, publishes diagnostics grouped by file, and
publishes empty diagnostic lists to clear files that became clean. Converted
immutable shared module API handles from `Rc` to `Arc` so the LSP backend state
is `Send + Sync`. Updated the README with `solveig lsp` start/test
instructions and added `scripts/lsp_smoke.py` as a stdio LSP smoke client.
Suites: build=pass (`cargo build --workspace`); run/diag/unit/core-lint/CST
roundtrip=pass (`cargo test --workspace`); focused LSP=pass (`cargo test -p
solveig-lsp --lib`); README LSP smoke=pass (`python3 scripts/lsp_smoke.py
tests/golden/diag/type_mismatch`); fmt+clippy=pass (`cargo fmt --all --check`;
`cargo clippy --workspace --all-targets -- -D warnings`); gc-stress=pass
(`env SOLVEIG_GC_STRESS=1 cargo test --workspace -p solveig-vm --lib`); `git
diff --check`=pass.
H12 acceptance checks: server lifecycle methods are wired; capabilities
advertise only the H12 stdio/full-sync diagnostics surface; diagnostics use
the shared `Diagnostic` and `SourceMap` conversion path with stable codes and
LSP ranges; every `tests/golden/diag` fixture is asserted for diagnostic code
and range; document lifecycle tests assert stale diagnostics are cleared; an
in-process tower-lsp backend test drives initialize/open/change with a paused
debounce clock.
Guide audit: clean; no global mutable state or parallel diagnostic types were
added, and production LSP files remain under the guide hard line limit.
Type registry: updated: LSP server state, workspace state, workspace check
unit, and protocol diagnostic DTO are now recorded.
Deviations: see DECISIONS.md #71.
Next: H13 Hover.

### 2026-07-29 — H13 DONE
Did: Added semantic hover to the retained driver artifacts and LSP server.
The driver now retains resolver reference spans, declaration-name spans,
explicit import spans, module display names, module paths, docs, and merged
identity tables in `CompilationArtifacts`. `HoverInfo` carries the source span,
signature/type/module heading, and optional docs; the existing `hover()` API
still returns only the signature string, while `hover_info()` and
`hover_at_position()` expose the richer payload. The LSP now advertises
`textDocument/hover`, checks against current overlays on hover requests,
panic-contains the request through the workspace boundary, and renders
Markdown with a fenced `solveig` block plus doc text. Added a focused hover
fixture covering local binder expression hover, top-level declarations,
imported definitions with docs, operators, constructors, class methods, module
imports, and source expressions inside `do` blocks. Updated README language
server docs.
Suites: build=pass (`cargo build --workspace`); run/diag/unit/core-lint/CST
roundtrip=pass (`cargo test --workspace`); focused hover=pass (`cargo test
--test hover_api`); focused LSP=pass (`cargo test -p solveig-lsp --lib`);
fmt+clippy=pass (`cargo fmt --all --check`; `cargo clippy --workspace
--all-targets -- -D warnings`); gc-stress=pass (`env SOLVEIG_GC_STRESS=1
cargo test --workspace -p solveig-vm --lib`); `git diff --check`=pass.
H13 acceptance checks: expression hover still returns innermost typed
expressions; definition declarations and references render full schemes;
constructors render full constructor types; class methods render their class
header and method scheme; module imports render the module name and path; doc
comments are included in both driver and LSP hover paths; the LSP returns
Markdown hover content with a source range.
Guide audit: clean; new hover semantics reuse compiler tables and retained
resolver data instead of a text scanner, public items were documented, and
changed production files remain at or below the guide hard line limit
(`frontend.rs` is exactly 700 lines).
Type registry: updated: `solveig_driver::HoverInfo` and the LSP
`lsp_types::Hover` boundary DTO are recorded.
Deviations: see DECISIONS.md #72.
Next: H14 Definition, references, symbols.

### 2026-07-29 — H14 DONE
Did: Added compiler-backed definition, references, document symbols, and
workspace symbols. The driver now exposes `definition()`/
`definition_at_position()`, `references()`/`references_at_position()`,
`document_symbols()`, and `workspace_symbols()` over retained artifacts.
Definitions and references reuse resolver side tables plus declaration spans;
references are project-wide and honor the LSP declaration toggle. Added
driver-owned `SourceSymbolKind`/`SourceSymbol` for declaration trees, with
function signatures/bodies deduplicated, constructors nested under data types,
and class methods nested under classes. The LSP now advertises and handles
`textDocument/definition`, `textDocument/references`,
`textDocument/documentSymbol`, and `workspace/symbol`, converting only at the
protocol boundary. Extended incremental/prelude caches with resolution side
tables and rebased reused user-module resolution spans onto current `FileId`s;
source path lookup now prefers the newest retained source snapshot so repeated
editor checks keep hover/navigation working. Expanded the hover fixture to
cover imported term/type/constructor/class/method references, added focused
driver navigation tests and an in-process LSP navigation test, and updated the
README language-server capability notes.
Suites: build=pass (`cargo build --workspace`); full workspace tests=pass
(`cargo test --workspace`); focused navigation/hover=pass (`cargo test --test
navigation_api --test hover_api`); focused LSP=pass (`cargo test -p
solveig-lsp --lib`); fmt+clippy=pass (`cargo fmt --all --check`; `cargo
clippy --workspace --all-targets -- -D warnings`); gc-stress=pass (`env
SOLVEIG_GC_STRESS=1 cargo test --workspace -p solveig-vm --lib`); `git diff
--check`=pass.
H14 acceptance checks: go-to-definition returns declaration spans for term,
type, constructor, class, and class-method references; references search across
the project and include/exclude declarations as requested; document symbols are
hierarchical; workspace symbols flatten nested declarations for search; LSP
capabilities and handlers are wired; repeated LSP requests over unchanged
overlays keep navigation data after incremental reuse.
Guide audit: clean; semantic logic stays in the driver, LSP types remain at the
boundary, new public items are documented, and changed production files remain
below the guide hard line limit (`compilation.rs` split to 682 lines;
`frontend.rs` split to 572 lines).
Type registry: updated: `SourceSymbolKind`, `SourceSymbol`, and LSP
`Location`/`DocumentSymbol`/`SymbolInformation` boundary DTOs are recorded.
Deviations: see DECISIONS.md #73.
Next: H15 Semantic tokens.

### 2026-07-29 — H15 DONE
Did: Added driver-owned semantic-token DTOs and extraction. The driver now
retains CST-derived semantic-token spans for every loaded project, even when
parse/check recovery prevents a checked artifact snapshot, and overlays
declaration/resolution information when available. Token classification covers
namespaces, types, classes, type parameters, parameters, variables, functions,
constructors, methods, keywords, operators, strings, numbers, comments, and
declaration/definition/readonly/default-library modifiers. The LSP now
advertises `textDocument/semanticTokens/full` with delta support, encodes
tokens relative to the negotiated UTF-8/UTF-16 positions, splits multiline
tokens into legal per-line protocol tokens, caches result ids, and answers
delta requests with a whole-document replace edit. Added a decoded golden
semantic-token fixture covering all H15 token categories, a mid-edit parse
error recovery test, encoder tests for multiline/delta encoding, and an
in-process LSP full/delta request test.
Suites: build=pass (`cargo build --workspace`); full workspace tests=pass
(`cargo test --workspace`); focused semantic tokens=pass (`cargo test --test
semantic_tokens_api`); focused LSP=pass (`cargo test -p solveig-lsp`);
fmt+clippy=pass (`cargo fmt --all --check`; `cargo clippy --workspace
--all-targets -- -D warnings`); gc-stress=pass (`SOLVEIG_GC_STRESS=1 cargo
test --workspace -p solveig-vm --lib`, also `SOLVEIG_GC_STRESS=1 cargo test
-p solveig-vm --lib`); `git diff --check`=pass. Note: the broader
`SOLVEIG_GC_STRESS=1 cargo test --workspace -p solveig-vm` form expanded into
the heavy integration golden suite and was interrupted after several minutes;
the VM/library stress gates above passed.
H15 acceptance checks: full and full/delta semantic-token requests are wired;
tokens come from the recovering CST plus retained typed/resolved artifacts, not
a regex pass; local binders, top-level functions, constructors, and class
methods are visually distinct; output is sorted, non-overlapping, and
protocol-relative; mid-edit parse errors still return useful tokens; decoded
golden coverage includes every H15 token category.
Guide audit: clean; LSP protocol DTOs stay at the LSP boundary, driver
semantic-token types are recorded in TYPE_REGISTRY.md, new public items are
documented, and touched production files remain below the guide hard line
limit (`semantic_tokens.rs` 670 lines; `compilation.rs` 687 lines).
Type registry: updated: `SourceSemanticTokenKind`,
`SourceSemanticTokenModifier`, `SourceSemanticTokenModifiers`,
`SourceSemanticToken`, and LSP semantic-token DTOs are recorded.
Deviations: see DECISIONS.md #74.
Next: H16 Typed holes and code actions.

### 2026-07-29 — H16 DONE
Did: Added compiler-backed typed-hole diagnostics and quick-fix code actions.
Typed holes now report as `Severity::Note`/CLI advice/LSP information while
still stopping executable compilation through the `Hole` phase. The LSP maps
hole notes to related information so bindings and valid fills are surfaced in
editor diagnostics. Added driver-owned `SourceTextEdit` and `SourceCodeAction`
payloads retained on `Compilation`, plus `code_actions_at_range()` over
UTF-8/UTF-16 source positions. The frontend now collects actions from
structured facts: `HoleInfo` suggestions fill `??`; resolver unknown-name
errors can add a missing selective import, including by scanning sibling `.sv`
files with a temporary parser session; missing instance-method errors add a
stub containing a typed hole; and successful checks offer inferred type
signature insertion for definitions without explicit signatures. The LSP now
advertises `textDocument/codeAction` quick fixes and converts only at the
protocol boundary into `WorkspaceEdit`/`TextEdit`. Updated README LSP capability
notes, the typed-hole diagnostic golden, TYPE_REGISTRY.md, and DECISIONS.md.
Suites: full workspace tests=pass (`cargo test --workspace`); focused code
actions=pass (`cargo test --test code_actions_api`); focused LSP=pass (`cargo
test -p solveig-lsp`); diagnostic goldens=pass (`cargo test --test
diagnostics_golden_runner`); fmt+clippy=pass (`cargo fmt --all --check`;
`cargo clippy --workspace --all-targets -- -D warnings`); `git diff
--check`=pass.
H16 acceptance checks: typed-hole diagnostics are informational and include
expected type plus context/suggestions; every H16 quick fix produces an edit
that rechecks to success or, for generated stubs, to a typed-hole-only state;
missing imports are suggested from project modules without changing the compile
graph; LSP code-action capability and workspace edits are tested in-process.
Guide audit: clean; semantic/action logic stays in the driver, LSP protocol
DTOs stay in `solveig-lsp`, no diagnostic string parsing was added, new public
items are documented, and no new global mutable state or `Result<_, String>`
paths were introduced.
Type registry: updated: `SourceTextEdit`, `SourceCodeAction`, and LSP
code-action DTOs are recorded.
Deviations: see DECISIONS.md #75.
Next: H17 Completion.

### 2026-07-29 — H17 DONE
Did: Added compiler-backed completion collection and LSP completion handling.
The driver now retains syntax-derived candidates for keywords, module path
segments, surface declarations, parameters, local lets, case-pattern binders,
and `do`-block binders so completion remains useful during parse/type errors.
Successful checks add typed candidates for current-module top-levels, imported
exports, constructors, types, classes, class methods, and checked local
binders. Completion filtering happens in the driver from `SourcePosition` and
the retained `SourceMap`, including qualified contexts such as `prelude.`. New
driver-owned `SourceCompletionItemKind` and `SourceCompletionItem` payloads
carry labels, categories, type/kind details when renderable, and doc comments.
The LSP now advertises `textDocument/completion`, triggers on `.`, converts
only at the protocol boundary into `CompletionItem`s, and returns qualified
prelude exports in-process.
Suites: full workspace tests=pass (`cargo test --workspace`); focused
completion=pass (`cargo test --test completion_api`); focused LSP
completion=pass (`cargo test -p solveig-lsp
server::tests::text_document_completion_returns_qualified_items`);
fmt+clippy=pass (`cargo fmt --all --check`; `cargo clippy --workspace
--all-targets -- -D warnings`); `git diff --check`=pass.
H17 acceptance checks: parameters are visible inside a body; `prelude.` lists
module segments and imported exports; `do` blocks expose prior binders; and
mid-edit parse errors still return keyword completions. Current-module
top-levels, imported exports, constructors, class methods, docs, and LSP
capability/request handling are covered by tests.
Guide audit: clean; semantic completion facts stay in the driver, LSP protocol
DTOs stay in `solveig-lsp`, no diagnostic string parsing was added, new public
items are documented, new completion modules are below the guide hard line
limit (`completion.rs` 400 lines; `completion/typed.rs` 507 lines), and no new
global mutable state or `Result<_, String>` paths were introduced.
Type registry: updated: `SourceCompletionItemKind`,
`SourceCompletionItem`, internal `SourceCompletionCandidate`, and LSP
completion DTOs are recorded.
Deviations: none.
Next: H18 Inlay hints.

### 2026-07-29 — H18 DONE
Did: Added compiler-backed inlay hints for inferred types. The driver now
retains source-level `SourceInlayHint`s for unannotated `let` bindings,
unannotated lambda parameters, and inferred return types for definitions
without explicit signatures. Hint collection uses checked type metadata and
parsed source spans, with a fallback for source `let` spans inside desugared
checked expressions; project-level collection runs over retained checked
modules so incremental reuse keeps hints available. Each category is gated by
`SourceInlayHintConfig`, and range filtering stays in the driver over
`SourceMap`/`SourcePosition` rather than LSP DTOs.

The LSP now advertises `textDocument/inlayHint`, converts driver hints only at
the protocol boundary, and returns `InlayHintKind::TYPE` labels in-process.
Updated README LSP capability notes and TYPE_REGISTRY.md.

Suites: full workspace tests=pass (`cargo test --workspace`); focused driver
inlay hints=pass (`cargo test --test inlay_hints_api`); focused LSP inlay
hint=pass (`cargo test -p solveig-lsp inlay_hint`); fmt+clippy=pass (`cargo
fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`);
`git diff --check`=pass.

H18 acceptance checks: unannotated local lets receive type hints; unannotated
lambda parameters receive type hints while annotated parameters are filtered by
source annotation state; signature-less definitions receive inferred return
type hints; category settings can disable groups independently; LSP capability
and request handling are covered by tests.

Guide audit: clean; inlay facts stay in the driver, LSP protocol DTOs stay in
`solveig-lsp`, no diagnostic string parsing was added, and the new collector is
isolated in `inlay_hints.rs`.

Type registry: updated: `SourceInlayHintKind`, `SourceInlayHintCategory`,
`SourceInlayHintConfig`, `SourceInlayHint`, and LSP inlay-hint DTOs are
recorded.
Deviations: none.
Next: H19 Remaining protocol features.

### 2026-07-29 — H19 DONE
Did: Added the remaining editor protocol features across the driver and LSP
boundary. The driver now exposes source-level document highlights, folding
ranges, CST-backed selection ranges, signature help, prepare-rename/rename
edits, and document links for module imports. Folding uses retained CSTs and
comment trivia; selection ranges walk token/node parents; highlights and rename
use semantic `DefId` references; signature help prefers retained callable
schemes and falls back to name-table rendering for named type IDs; document
links resolve import module-name spans to target source paths.

The LSP now advertises and handles `textDocument/documentHighlight`,
`textDocument/foldingRange`, `textDocument/selectionRange`,
`textDocument/signatureHelp`, `textDocument/prepareRename`,
`textDocument/rename`, and `textDocument/documentLink`. Protocol DTOs are
created only in `solveig-lsp`, with source-map range conversion, URI conversion,
and plain `WorkspaceEdit` changes for rename.

Suites: full workspace tests=pass (`cargo test --workspace`); focused driver
H19=pass (`cargo test --test editor_protocol_api`); focused LSP H19=pass
(`cargo test -p solveig-lsp
text_document_editor_protocol_requests_return_results`); focused LSP
package=pass (`cargo test -p solveig-lsp`); fmt+clippy=pass (`cargo fmt --all
--check`; `cargo clippy --workspace --all-targets -- -D warnings`);
`git diff --check`=pass.

H19 acceptance checks: current-document semantic highlights are returned;
folding covers comment blocks plus definition/case/do syntax regions;
selection ranges expand from CST tokens to parent nodes; signature help returns
callable labels and active parameter indexes for applications; prepare-rename
returns the selected source range and placeholder; rename returns project-wide
source edits over editable files; import module names become document links.
In-process LSP tests cover capability advertisement and all H19 request paths.

Guide audit: clean; semantic editor facts stay in the driver, LSP protocol
DTOs stay in `solveig-lsp`, syntax-only features use the retained CST, no
diagnostic string parsing or regex scraping was added, and rename reuses
driver-owned `SourceTextEdit` rather than adding a second edit type.

Type registry: updated: H19 source DTOs (`SourceDocumentHighlight*`,
`SourceFoldingRange*`, `SourceSelectionRange`, `SourceSignature*`,
`SourceDocumentLink`) and H19 LSP protocol DTOs are recorded.
Deviations: none.
Next: H20 VS Code extension rewrite; this is the step where testing the LSP
from VS Code becomes meaningful because `solveig_vscode` must start
`solveig lsp` instead of using its old regex providers.

### 2026-07-29 — H20 DONE
Did: Rewrote `solveig_vscode` around `vscode-languageclient` so the VS Code
extension starts `solveig lsp` over stdio instead of registering its own
regex-based completion and document-symbol providers. Added server discovery
through `solveig.server.path` with fallback to `solveig` on PATH and clear
startup errors, plus restart/output/trace/type-at-cursor commands and a status
bar item. Moved snippets into a contributed snippets file, added a `$solveig`
problem matcher, added extension development launch config, added VSIX
packaging hygiene, ignored generated `.vsix` artifacts, and added `just
install` / `just uninstall` convenience commands. Expanded the root README and
the extension README with user-facing Solveig command install/uninstall,
extension install/uninstall, configuration, usage, problem-matcher, update, and
contributor debug workflows.

Suites: extension syntax=pass (`npm run check` in `solveig_vscode`); extension
package=pass (`npm run package -- --out /tmp/solveig.vsix`); root debug
binary=pass (`cargo build`); focused LSP=pass (`cargo test -p solveig-lsp`);
`git diff --check`=pass. Note: `npm install` reported audit warnings in the
JavaScript dependency tree; no broad dependency/audit rewrite was done in H20.

H20 acceptance checks: regex completion/document-symbol providers are gone;
snippets compose with server completions through `contributes.snippets`; the
extension launches `solveig lsp`; `Solveig: Server Path` can point at a local
debug binary; server restart/output/trace/type-at-cursor commands are
registered; the status bar reflects server state; a task problem matcher is
contributed; packaged `.vsix` output is excluded from source control; and the
documented development loop supports VS Code Extension Development Host and
local extension installation.

Guide audit: clean; extension behavior delegates editor intelligence to the
language server rather than duplicating semantic scraping in JavaScript, docs
are user-oriented, and no compiler/VM ownership boundaries changed.
Type registry: unchanged.
Deviations: none.
Next: H21 TextMate grammar refresh.

### 2026-07-29 — H20 FOLLOW-UP DONE
Did: Addressed first VS Code LSP usability feedback after H20. Hover payloads
now include definition provenance, so imported functions and types show their
defining module/source file in addition to their type/signature and docs. LSP
hover Markdown now trims signature/doc/provenance lines before rendering to
avoid inherited left padding. Inlay hints now show inferred full signatures for
definitions without explicit signatures and add default-on hints for top-level
function parameters; the old return-type-only top-level hint was removed. LSP
inlay conversion now requests explicit left/right padding. Workspace selection
now detects nested Solveig projects under a broad VS Code workspace folder
instead of reusing one stale compilation for every `.sv` file under that
folder.

Suites: focused hover=pass (`cargo test --test hover_api`); focused inlay
hints=pass (`cargo test --test inlay_hints_api`); focused LSP=pass (`cargo
test -p solveig-lsp`); full workspace tests=pass (`cargo test --workspace`);
fmt+clippy=pass (`cargo fmt --all --check`; `cargo clippy --workspace
--all-targets -- -D warnings`); `git diff --check`=pass.

Acceptance checks: imported function/type hover includes provenance; case
scrutinee and `if` condition/branch hover positions are pinned by tests;
signature-less functions get full inferred signature hints; function arguments
get type hints; LSP inlay hints have explicit padding; two nested Solveig
projects under one non-project VS Code workspace root keep separate
compilations and both hover correctly without restarting the server.

Guide audit: clean; provenance remains a driver hover fact before LSP Markdown
formatting, inlay payloads stay driver-owned, and workspace-root selection
stays in `solveig-lsp`.
Type registry: updated: `HoverInfo` provenance and inlay hint categories now
cover function parameters and inferred signatures.
Deviations: none.
Next: H21 TextMate grammar refresh.

### 2026-07-29 — H20 FOLLOW-UP 2 DONE
Did: Addressed the second VS Code LSP usability feedback batch. Selective
import names now retain exact spans and become editor-visible semantic
references, so hover/definition/references/highlighting work on names inside
`import M(name, Type, Constructor, method)`. Hover now keeps exact local
binder facts for function parameters, lambda parameters, let/do binders, do
binder references, and case pattern variables; pattern variable types are
derived from the checked scrutinee type plus constructor table entries. Hover
and navigation now ignore non-atomic generated reference spans, preventing
desugared `thenM`/`bind` helper names from leaking into user-facing editor
features. Editor request paths now reuse retained check artifacts when the
current check result is still valid, reducing repeated highlighting/checking
work. Table-backed type/class pretty printing now falls back to `Names`
display instead of panicking when an editor request renders a type whose table
entry is missing.

Suites: focused hover/navigation/semantic/inlay=pass (`cargo test --test
hover_api --test navigation_api --test semantic_tokens_api --test
inlay_hints_api`); focused LSP=pass (`cargo test -p solveig-lsp`); full
workspace tests=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt
--all --check`; `cargo clippy --workspace --all-targets -- -D warnings`);
`git diff --check`=pass; build=pass (`cargo build`).

Acceptance checks: selected import-list names hover and go to their
definitions; imported names still show provenance; do-block hovers no longer
show generated `thenM`/`bind`; function and nested-lambda declaration hovers
show inferred parameter types; do binders and later do references hover; the
`parseCard` `MkPair question answer` pattern variables hover as `String`; the
pretty-printer no longer panics on missing table entries; semantic token
goldens now classify selective import items by their resolved semantic kind.

Guide audit: clean; import item spans reuse `Spanned<Symbol>` rather than a
parallel import-item type, user-facing editor facts stay in the driver before
LSP DTO conversion, generated references are filtered at lookup time rather
than changing resolver semantics, and diagnostic goldens remain unchanged.
Type registry: updated: selective import item spans.
Deviations: none.
Next: H21 TextMate grammar refresh.

### 2026-07-29 — H20 FOLLOW-UP 3 DONE
Did: Tightened hover behavior for user-written local references after VS Code
testing exposed ambiguous expression hovers. Function parameters, lambda
parameters, let binders, and case-pattern binders now emit exact local hover
facts for their visible references, so cursoring over `askCards cards = mapM
askCard cards` reports the final `cards` as `cards : List QuizCard` instead
of the partial application type. Case arm variables in `parseCard` now hover
as their pattern-bound `String` values both at the pattern site and in the arm
body. Added a quiz-game token audit test that lexes selected real source
lines and queries hover at each visible token offset, giving us a repeatable
simulation of cursor hover behavior for the sensitive LSP cases.

Suites: focused hover=pass (`cargo test --test hover_api`); focused LSP=pass
(`cargo test -p solveig-lsp`); full workspace tests=pass (`cargo test
--workspace`); fmt+clippy=pass (`cargo fmt --all --check`; `cargo clippy
--workspace --all-targets -- -D warnings`); `git diff --check`=pass;
build=pass (`cargo build`).

Acceptance checks: `askCards` parameter references hover as locals; nested
lambda parameter references hover as locals; `parseCard` pattern-bound
references hover as `String`; selected quiz-game hover tokens are snapshotted
and assert that generated `thenM`/`bind` helpers do not leak into hover text.

Guide audit: clean; the fix stays in driver-owned source hover facts before
LSP Markdown conversion, uses the existing surface AST visibility traversal,
and does not add protocol DTOs or resolver-side semantic rewrites.
Type registry: unchanged.
Deviations: none.
Next: expand the hover-audit approach beyond selected quiz-game lines if more
VS Code quirks surface, then continue H21 TextMate grammar refresh.

### 2026-07-29 — H21 DONE + H23 STARTED
Did: Refreshed the VS Code TextMate grammar and language configuration for
current Solveig syntax: char literals, float literals, updated string escapes,
fixity declarations, `type`/`default` keywords, backticked identifiers, and
symbolic operators. Started H23 with `docs/lsp.md` and a driver-level
robustness harness that sweeps `examples/scry` and `examples/smoke_suite`
token-by-token across hover, definition, references, document highlights,
selection ranges, signature help, completions, semantic tokens, folding ranges,
document links, and inlay hints.

Found and fixed during the first sweep: expression fallback hover was attaching
types to syntax-only tokens such as `case`, `of`, `=>`, parentheses, list
brackets, and `::`; import-line hover covered punctuation instead of only the
module path; generated zero-width checked expressions could surface as hover
targets; duplicate source-map entries could choose a file id without retained
editor artifacts, making imported modules behave like hover was missing; and
typed-hole modules stopped before retaining editor facts. H22 is intentionally
deferred per owner request; do not start Neovim or other editor config work
until explicitly resumed.

Suites: focused robustness=pass (`cargo test --test lsp_robustness_api`);
focused hover=pass (`cargo test --test hover_api`); focused LSP=pass (`cargo
test -p solveig-lsp`); full workspace tests=pass (`cargo test --workspace`);
fmt+clippy=pass (`cargo fmt --all --check`; `cargo clippy --workspace
--all-targets -- -D warnings`); extension syntax=pass (`npm run check` in
`solveig_vscode`); JSON grammar/config/package parse=pass; `git diff
--check`=pass; build=pass (`cargo build`); VSIX package=pass (`npm run
package -- --out /tmp/solveig.vsix`, with the existing missing repository,
missing license, and bundling/vscodeignore warnings).

Acceptance checks: H21 syntax coverage is refreshed without adding editor
semantics outside the language server; case-expression hover snapshots now
cover real `scry` parser/solver and `smoke_suite` brainfuck examples; syntax
tokens do not hover; case scrutinees, constructors, pattern variables, and RHS
references do hover; editor queries over the two example projects complete
without panics and validate result spans.

Guide audit: clean; TextMate remains lexical only, semantic behavior stays in
the driver before LSP conversion, and the robustness plan documents user-facing
behavior rather than tower-lsp/compiler-internal details.
Type registry: unchanged.
Deviations: H22 deferred at owner request; H23 is only started, not complete,
because realistic edit-session and randomized robustness checks are still
pending.
Next: continue H23 with realistic VS Code-style edit sessions and randomized
survivability checks; keep H22 deferred.

### 2026-07-29 — H23 HOVER ROBUSTNESS PASS
Did: Tightened hover correctness around the concrete VS Code quirks found in
the quiz-game, `scry`, and `smoke_suite` examples. Literal tokens now hover as
their own literal type, so strings containing operator-looking text such as
`"/"` and `"> "` no longer borrow unrelated function types. Parenthesized
expressions now emit exact hover facts for the expression inside the
parentheses. Source `::` now resolves through the visible token span and hovers
as the Prelude `Cons` constructor in expressions and patterns. Source `[]`
now hovers as the Prelude `Nil` constructor. Explicit instance method bodies
now get the same local hover collection as ordinary functions, covering method
names, method parameters, parameter references, and nested lambdas.

Also refined the robustness audit so a user-written `bind` method is not
mistaken for a generated do-block helper leak, while generated `thenM` and
non-source `bind` hovers remain forbidden. Added focused quiz-game hover tests
for `summaryLine`, `askCard`, `splitLines`, cons patterns, and
`Functor (State s)` instance bodies. Updated the real-project token snapshots
to pin the new intended behavior for `::`, `[]`, and parenthesized
expressions.

Suites: focused hover=pass (`cargo test --test hover_api -- --nocapture`);
focused robustness=pass (`cargo test --test lsp_robustness_api -- --nocapture`);
full workspace tests=pass (`cargo test --workspace`); fmt+clippy=pass
(`cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D
warnings`); `git diff --check`=pass; build=pass (`cargo build`).

Acceptance checks: hovering inside string literals reports `String`; hovering
opening/closing parens reports the grouped expression type; hovering `::`
reports `Cons`; hovering `[]` reports `Nil`; explicit typeclass instance
methods now expose local parameter hovers; real-project token sweeps over
`scry` and `smoke_suite` complete without panics or invalid spans.

Guide audit: clean so far; semantic hover policy stays in the driver and tests
operate through public driver APIs rather than editor-specific JavaScript.
Type registry: unchanged.
Deviations: class default method bodies are still less complete than ordinary
functions and explicit instance method bodies because checked default bodies
are not retained in the class artifacts.
Next: continue H23 with realistic edit sessions and random edit survivability.

### 2026-07-30 — H23 SHARED SCC AND TYPECLASS RECURSION AUDIT
Did: Replaced duplicate local Tarjan implementations in `solveig-check` with
a shared crate-private SCC helper backed by `petgraph::algo::tarjan_scc`.
The helper accepts `item -> dependency` edges and returns dependency-first
SCCs with source-order tie breaking, so data-kind inference and top-level
function checking share one deterministic dependency contract.

Added typeclass-focused regressions around the recursive signature-less
function path. Explicit qualified recursive signatures still check and retain
their `Eq a => ...` hover; signature-less recursion with concrete typeclass
evidence, such as `Eq Int`, checks and offers an inferred signature; and a
signature-less function that would require inferring a new qualified
constraint still reports a typeclass error instead of producing a misleading
inferred-signature action.

Suites: shared checker tests=pass (`cargo test -p solveig-check --
--nocapture`); code-action/typeclass recursion tests=pass (`cargo test --test
code_actions_api -- --nocapture`); type goldens=pass (`cargo test --test
checker_type_golden -- --nocapture`); run goldens=pass (`cargo test --test
golden_runner -- --nocapture`); diagnostic goldens=pass (`cargo test --test
diagnostics_golden_runner -- --nocapture`); runtime captures=pass (`cargo
test --test run_project_capture -- --nocapture`); focused LSP/hover/
robustness/completion/incremental suites=pass; full workspace tests=pass
(`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --all --check`;
`cargo clippy --workspace --all-targets -- -D warnings`); extension
syntax=pass (`npm run check` in `solveig_vscode`); `git diff --check`=pass;
build=pass (`cargo build`).

Acceptance checks: data-kind inference and function checking now use the same
SCC helper; recursive function SCC ordering stays dependency-first and stable;
existing typeclass examples and golden programs still pass; unsupported
qualified-signature inference remains a clear typeclass diagnostic.

Guide audit: clean; this stays inside checker/driver internals and preserves
the public editor-facing behavior.
Type registry: unchanged.
Deviations: none.
Next: continue H23 with longer multi-edit and multi-module survivability
sweeps, especially transient parse/type errors while buffers are open.

### 2026-07-29 — H23 RECURSIVE SIGNATURELESS DEFS AND SAVE-CACHE HINTS
Did: Fixed the core typechecker issue behind signature-less recursive
top-level functions. The checker now dependency-groups module functions,
seeds monomorphic placeholders for recursive unannotated groups, checks the
group with those placeholders in scope, and generalizes successful inferred
signatures after the group is solved. This covers direct recursion like
`goalsFromSExps` and forward references inside recursive groups without
reporting the function as not in scope.

Also fixed the save-time blue-squiggle disappearance at the driver artifact
layer. Inferred-signature quick fixes and typed module completions are now
rebuilt from the retained checked project every successful check, including
incrementally reused modules after a save or file-watcher refresh. This avoids
the "works while editing, vanishes after save" behavior without making the LSP
special-case the diagnostic.

Suites: focused recursion/signature actions=pass (`cargo test --test
code_actions_api -- --nocapture`); focused LSP save lifecycle=pass (`cargo
test -p solveig-lsp -- --nocapture`); hover+robustness sweep=pass (`cargo
test --test hover_api --test lsp_robustness_api -- --nocapture`); check crate
tests=pass (`cargo test -p solveig-check -- --nocapture`); full workspace
tests=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --all
--check`; `cargo clippy --workspace --all-targets -- -D warnings`);
extension syntax=pass (`npm run check` in `solveig_vscode`); `git diff
--check`=pass; build=pass (`cargo build`).

Acceptance checks: removing `goalsFromSExps`' signature still checks and
offers the inferred signature quick fix; direct signature-less recursion
infers a generalized list-to-int signature; saving a signature-less recursive
function keeps the blue/info missing-signature hint and hover alive; reused
modules keep editor artifacts available after incremental checks.

Guide audit: clean; recursive inference is implemented in the checker and
editor hints remain derived from driver actions, not LSP-only state.
Type registry: unchanged.
Deviations: none.
Next: continue H23 with longer multi-edit and multi-module survivability
sweeps, especially transient parse/type errors while buffers are open.

### 2026-07-29 — H23 EDIT-SESSION AND SIGNATURE-HINT STABILIZATION
Did: Added LSP initialization settings for editor hints. VS Code now disables
inline inlay hints by default while keeping hover, diagnostics, and quick fixes
active; it enables top-level missing-signature editor hints by default and
passes both settings to `solveig lsp` on startup. Inferred-signature quick
fixes are now tagged in the driver, allowing the LSP to derive editor-only
blue/info diagnostics without adding those notes to CLI/compiler diagnostics.

Added regression coverage for documentation on type and constructor hovers,
for the inferred-signature quick fix category, for configurable LSP
signature-hint diagnostics/actions, for disabled inlay hints, and for the real
open/change/save lifecycle where adding an unannotated helper function must not
break hovers until VS Code restarts. Updated the robustness snapshot to match
the current `scry/parser.sv` line layout after the source gained one blank
line near the top.

Suites: focused hover+code-actions=pass (`cargo test --test hover_api --test
code_actions_api -- --nocapture`); focused LSP=pass (`cargo test -p
solveig-lsp -- --nocapture`); robustness=pass (`cargo test --test
lsp_robustness_api -- --nocapture`); full workspace tests=pass (`cargo test
--workspace`, serial rerun); fmt+clippy=pass (`cargo fmt --all --check`;
`cargo clippy --workspace --all-targets -- -D warnings`); extension syntax=pass
(`npm run check` in `solveig_vscode`); `git diff --check`=pass; build=pass
(`cargo build`).

Acceptance checks: doc comments appear on hover for documented functions,
types, constructors, classes, and methods; saving an edited file with a new
signature-less top-level function keeps same-session hover working for both
new and existing definitions; VS Code inlay hints are off by default; missing
top-level signatures can show a blue/info editor hint and quick fix when
Solveig inferred a signature.

Guide audit: clean; missing-signature diagnostics are editor-facing LSP
payloads derived from typed driver artifacts rather than compiler diagnostics.
Type registry: unchanged.
Deviations: H23 remains in progress; randomized/multi-edit survivability is
still a good next hardening pass.
Next: continue H23 with longer edit-session sweeps, especially incomplete
definitions, imports changing under open buffers, and multi-project windows.

### 2026-07-29 — H23 WILDCARD TYPES AND LIST LITERAL HOVERS
Did: Refined wildcard hover behavior from "quiet" to "exact typed pattern
hover only." The `_` token still cannot use broad checked-expression fallback,
so it no longer borrows a surrounding `case` result type, but wildcard
patterns now emit `_ : <matched type>` from the same pattern typing path used
for pattern binders. Covered wildcard arms, cons-tail wildcards, and
constructor-argument wildcards in `scry`.

Also made non-empty list literals preserve their full bracket span in the
surface expression produced by parser desugaring. Grouped-expression hover
facts now cover both parentheses and list brackets, so `[1, 2, 3]` hovers as
`List Int` and an inner list in a nested list hovers independently from the
outer `List (List Int)`. Empty `[]` keeps the direct `Nil` constructor hover.

Suites: focused hover+robustness=pass (`cargo test --test hover_api --test
lsp_robustness_api -- --nocapture`); full workspace tests=pass (`cargo test
--workspace`); fmt+clippy=pass (`cargo fmt --all --check`; `cargo clippy
--workspace --all-targets -- -D warnings`); `git diff --check`=pass;
build=pass (`cargo build`).

Acceptance checks: wildcard hovers in `scry` show their matched type without
case-result leakage; non-empty list literal opening/closing brackets show the
list expression type; nested list literals show inner and outer list types at
their respective brackets; `[]` still reports `Nil`.

Guide audit: clean; list hover support uses retained source spans and driver
hover facts rather than adding editor-specific logic.
Type registry: unchanged.
Deviations: none.
Next: continue H23 with realistic edit sessions and random edit survivability.

### 2026-07-29 — H23 WILDCARD HOVER STABILIZATION
Did: Stabilized pattern wildcard hover behavior after VS Code testing in
`examples/scry/src/scry/parser.sv`. The `_` token is no longer allowed to use
the broad checked-expression fallback, so wildcard patterns stay quiet instead
of borrowing the surrounding `case` expression type. Added a focused regression
covering a wildcard arm, a cons-tail wildcard, and a constructor-argument
wildcard in `scry`; also added `_` to the real-project robustness audit's
syntax-like no-hover token list.

Suites: focused hover+robustness=pass (`cargo test --test hover_api --test
lsp_robustness_api -- --nocapture`); full workspace tests=pass (`cargo test
--workspace`); fmt+clippy=pass (`cargo fmt --all --check`; `cargo clippy
--workspace --all-targets -- -D warnings`); `git diff --check`=pass;
build=pass (`cargo build`).

Acceptance checks: wildcard hovers in `scry` stay empty while case scrutinees,
constructors, pattern binders, `::`, `[]`, literals, and parenthesized
expressions keep their intended hovers.

Guide audit: clean; this remains a driver-level token policy backed by public
driver API tests.
Type registry: unchanged.
Deviations: none.
Next: continue H23 with realistic edit sessions and random edit survivability.

### 2026-07-30 — v4 PLAN REVISION (owner + reviewer, no code changed)
Did: Third independent review of the post-M/post-H state (SOLVEIG_REVIEW_3.md,
8 findings). Plan revised: Phase R (repair) added as a hard gate covering
inference correctness, CST structure and IDE architecture; Phase S (packages,
prelude as an implicit library, stdlib) and Phase T (formatter) added; H22
deferred, H23 superseded by R10/R11, H24 moved to Phase T; register machine and
ANF cancelled. New documents: ARCHITECTURE.md (layer responsibilities and the
anti-dumpster test), LIBRARIES.md (approved dependency table),
SOLVEIG_REVIEW_3.md. CODE_GUIDE rewritten with a strict clippy config, the
`ice!` convention, and a "don't write C in Rust" standard.
See DECISIONS.md #57–#65 for the full set of revisions and their reasons.
Suites: not run (no code changed in this session).
Guide audit: n/a. Architecture: n/a. Type registry: n/a. Libraries added: none.
Deviations: n/a.
Next: **R1** (predicate splitting). Phase R is a hard gate before S, T, I and
everything after. Read SOLVEIG_REVIEW_3.md and ARCHITECTURE.md first.

### 2026-07-30 — R1 DONE
Did: Implemented THIH §7.4-7.5 predicate splitting for inferred top-level
definitions. Signatureless constrained definitions now retain unresolved
non-concrete predicates in the inferred scheme and wrap checked core bodies in
matching `EvAbs` binders. Evidence solving can use earlier retained predicates
while splitting the same binding, so superclass evidence avoids redundant
constraints (`Ord a` covers `Eq a` when required). Concrete unsatisfied
constraints still report `TC0013`.

Added `TC0021 AmbiguousConstraints` for retained constraints whose type
variables do not appear in the inferred result type, with no defaulting; see
DECISIONS.md #76. Added exact inferred-scheme goldens for signatureless
constrained definitions, mutual recursion, and superclass entailment; added a
diagnostic golden for ambiguity; updated the editor code-action regression that
previously expected qualified signatureless recursion to fail; added a core
linter check that `Scheme.predicates` and leading `EvAbs` binders agree in
count and order. Fixed a pre-existing parallel completion-test temp-directory
collision exposed while running stressed commands.

Suites: run=pass (`cargo test --workspace`, includes golden run cases);
diag=pass (`cargo test --workspace`, includes diagnostics goldens);
unit=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites: `cargo test -p solveig-check`=pass; `cargo test
--test checker_type_golden`=pass; `cargo test --test code_actions_api
signatureless_recursive_function`=pass; `cargo test --test hover_api`=pass;
`cargo test --test lsp_robustness_api`=pass; `SOLVEIG_GC_STRESS=1 cargo test
-p solveig-vm`=pass while investigating the old unconditional gate.
Guide audit: clean; clippy findings were fixed by naming the generalized
inference result and tightening slice clones.
Architecture: owning crate = solveig-check, one-sentence responsibility served
= bidirectional type checking, evidence solving, generalization, and core
linter invariants. Diagnostic rendering shape added in solveig-base only.
Type registry: unchanged.
Libraries added: none.
Deviations: GC stress is now conditional per updated STARTER_PROMPT.md and
PLAN_OVERVIEW.md I8; R1 correctly records `gc-stress=n/a` because it did not
touch runtime code.
Next: R2 binding-group hygiene: thread group context uniformly, collect sibling
errors, and verify SCC ordering determinism.

### 2026-07-30 — R2 DONE
Did: Finished binding-group hygiene. The non-placeholder inferred path now
threads the current group context instead of starting from a fresh context.
Binding-group checking takes and restores a checker checkpoint around each
sibling attempt, so a failed definition does not poison the next sibling and the
group can report multiple errors before the group is rejected. Module graph
ordering in solveig-resolve is now dependency-first with explicit name
tie-breaking, independent of hash-map or petgraph traversal order.

Also fixed the inferred-signature editor spelling used by quick fixes and
optional inferred-signature inlay hints. Inserted signatures now use source
syntax, for example `triple : forall a. Num a => a -> a -> a -> a`, with ASCII
`forall`, small canonical type variable names, and no `(: *)` kind noise.

Suites: run=pass (`cargo test --workspace`, includes golden run cases);
diag=pass (`cargo test --workspace`, includes diagnostics goldens);
unit=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites: `cargo test --test code_actions_api
inferred_signature_action_inserts_source_friendly_polymorphic_scheme`=pass;
`cargo test --test inlay_hints_api
inferred_signature_inlay_uses_source_friendly_scheme_text`=pass; `cargo test
--test checking_granularity mutually_recursive_sibling_errors_are_all_reported`=pass;
`cargo test -p solveig-resolve
module_order_is_dependency_first_with_name_tie_breaking`=pass; `cargo build
--workspace`=pass.
Guide audit: clean; no new libraries, no architecture drift. The checker
checkpoint is intentionally scoped to error recovery inside one binding group.
Architecture: owning crates = solveig-check for checking hygiene,
solveig-resolve for project module order, solveig-driver for source-level editor
signature rendering. One-sentence responsibility served = keep inference,
project ordering, and editor edits deterministic and user-facing without moving
runtime boundaries.
Type registry: unchanged.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because R2 did not touch
solveig-vm, solveig-lower, or VM heap allocation.
Next: R3 trivia ownership and node spans.

### 2026-07-30 — R3 DONE
Did: Reworked CST trivia ownership without changing the token stream. Trivia
tokens emitted before the first meaningful token of a nested subtree are now
placed in the surrounding parent before that subtree, instead of being buried
inside the innermost leaf. Node spans are computed from meaningful source tokens
only, excluding trivia, synthetic layout tokens, and EOF; empty recovery nodes
and diagnostic anchors still retain useful spans. `node_at_offset` now treats
non-empty CST spans as half-open byte ranges, matching the rest of the source
span model. Text reconstruction remains byte-exact because all original tokens
are still present and ordered in the CST.

Added CST unit coverage for leading-trivia parent placement and leaf/node spans
around types and expression atoms. Refreshed all ten CST goldens authorized by
R3; representative changes show `NamePath @15..19` spanning `Pair` instead of
`" Pair"`, and leading constructor/method docs moving out of leaf descendants
while staying losslessly present for R4's explicit attachment work.

Suites: run=pass (`cargo test --workspace`, includes golden run cases);
diag=pass (`cargo test --workspace`, includes diagnostics goldens);
unit=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`; `cargo test -p
solveig-syntax`; `cargo test --test cst_golden_runner`)
Additional focused suites: `cargo test -p solveig-syntax cst_`=pass; `cargo
test --test hover_api --test lsp_robustness_api`=pass; `cargo test -p
solveig-lsp`=pass; `cargo test --test editor_protocol_api`=pass; `cargo build
--workspace`=pass; `git diff --check`=pass.
Guide audit: clean; no new libraries, no architecture drift. The builder keeps
one CST and one parser event stream; the placement state is local to
`SyntaxTree::from_events`.
Architecture: owning crate = solveig-syntax. One-sentence responsibility served
= the syntax crate owns lossless CST construction and source spans without
teaching parser, driver, or LSP code new position heuristics.
Type registry: unchanged.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
solveig-vm, solveig-lower, or VM heap allocation.
Next: R4 deliberate comment attachment.

### 2026-07-30 — R4 DONE
Did: Made doc-comment attachment an explicit CST artifact. `SyntaxTree` now
stores leading and trailing comment attachments keyed by the meaningful token
they document, while keeping the comment tokens in their original child
positions for byte-exact reconstruction. CST-to-AST lowering no longer scans
neighboring source spans for docs; it asks the CST for comments attached to the
current/previous significant token and then filters `-- |` / `-- ^` markers.

Added CST tests for leading/trailing doc attachment, blank-line separation, and
parser lowering through explicit attachments, including the case where an
ordinary comment sits above the nearest doc line. The `doc_comments` CST golden
now prints `leading-comment` / `trailing-comment` attachment lines, making the
relationship visible instead of positional accident. Recorded decision #77:
attachments are token-keyed because class method signatures do not have their
own CST nodes until R5; this avoids inventing a structural node early or
attaching method docs to the whole class.

Suites: run=pass (`cargo test --workspace`, includes golden run cases);
diag=pass (`cargo test --workspace`, includes diagnostics goldens);
unit=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`; `cargo test -p
solveig-syntax`; `cargo test --test cst_golden_runner`)
Additional focused suites: `cargo test -p solveig-syntax cst_`=pass; `cargo
test --test doc_comments`=pass; `cargo test --test hover_api --test
completion_api --test navigation_api`=pass; `cargo test -p solveig-resolve
module_api_filtered_imports_retain_docs`=pass; `cargo build --workspace`=pass;
`git diff --check`=pass.
Guide audit: clean; no new libraries, no architecture drift. The old
doc-comment neighbor scan was deleted from lowering; comment adjacency is now
computed once during CST construction.
Architecture: owning crate = solveig-syntax. One-sentence responsibility served
= the syntax crate owns lossless CST construction and CST-to-AST lowering of
source documentation without teaching resolver, driver, or LSP code comment
placement rules.
Type registry: updated `SyntaxTree` to include explicit comment attachments.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
solveig-vm, solveig-lower, or VM heap allocation.
Next: R5 structural cleanups + spans-only CST + text-size/la-arena.

### 2026-07-30 — R2 TYPE-VAR KIND HOVER FOLLOW-UP DONE
Did: Broadened type-variable kind hovers from only explicit `forall`
binders to source type-variable uses and binding sites across signatures,
data declarations, type aliases, class declarations, class method signatures,
superclass predicates, and instance heads/contexts. This includes bundled
prelude/typeclass files, so hovering `a` in `class Eq a where`, `f` in
`class Functor f where`, `f` inside `f a`, and `a` inside
`instance Eq a => Eq (List a) where` reports the solved kind. The collector
retains these as frontend hover artifacts only; it does not feed anything back
into checking.

Suites: run=pass (`cargo test --workspace`, includes golden run cases);
diag=pass (`cargo test --workspace`, includes diagnostics goldens);
unit=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites: `cargo test --test hover_api`=pass; `cargo test
--test lsp_robustness_api`=pass; `cargo test -p solveig-lsp`=pass; `cargo
test --test code_actions_api --test inlay_hints_api`=pass; `cargo test --test
checker_type_golden`=pass; `cargo build --workspace`=pass; `git diff
--check`=pass.
Guide audit: clean; no new libraries, no architecture drift.
Architecture: owning crate = solveig-driver. One-sentence responsibility
served = editor hover retention maps checked kind information back onto
source-level type variables without altering resolve/check semantics.
Type registry: unchanged.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
solveig-vm, solveig-lower, or VM heap allocation.
Next: R3 trivia ownership and node spans.

### 2026-07-30 — R2 FOLLOW-UP DONE
Did: Reused the source-friendly signature renderer in hover value signatures.
Explicit top-level and class-method signatures now prefer the exact source text
when available, so user-written forms such as `[a]` stay visible. Inferred
function hovers, constructor hovers, and prelude value hovers use ASCII
`forall`, preserve meaningful source tyvar names, and avoid internal `t287`
style generated names and `(: *)` kind annotations. Type and class/kind hovers
remain unchanged for now.

Suites: run=pass (`cargo test --workspace`, includes golden run cases);
diag=pass (`cargo test --workspace`, includes diagnostics goldens);
unit=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites: `cargo test --test hover_api -- --nocapture`=pass;
`cargo test --test lsp_robustness_api -- --nocapture`=pass; `cargo test
-p solveig-lsp --lib`=pass; `cargo build --workspace`=pass; `git diff
--check`=pass.
Guide audit: clean; no new libraries, no architecture drift.
Architecture: owning crates = solveig-driver and solveig-lsp. One-sentence
responsibility served = editor hovers render user-facing signatures from
retained frontend artifacts while preserving checked compiler semantics.
Type registry: unchanged.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
solveig-vm, solveig-lower, or VM heap allocation.
Next: R3 trivia ownership and node spans.

### 2026-07-30 — R2 DISPLAY FOLLOW-UP DONE
Did: Standardized user-facing inferred type rendering around ASCII `forall`,
un-kinded forall binders, stable small type variable names, and source list
syntax (`[a]`, `[[Int]]`, etc.) for inferred/generated output. Explicit source
signatures still win where retained source text exists, so user-written
signatures remain verbatim. Signature help now reuses the source-signature
renderer instead of carrying a separate old pretty-printer. Hover over explicit
`forall` binders in signatures now reports the binder kind directly, e.g.
`a : *` and `f : * -> *`, without putting kind noise back into signatures.

Suites: run=pass (`cargo test --workspace`, includes golden run cases);
diag=pass (`cargo test --workspace`, includes diagnostics goldens);
unit=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites: `cargo test -p solveig-ast`=pass; `cargo check
-p solveig-driver`=pass; `cargo test --test checker_type_golden`=pass; `cargo
test --test hover_api`=pass; `cargo test --test lsp_robustness_api`=pass;
`cargo test --test code_actions_api --test inlay_hints_api`=pass; `cargo test
-p solveig-lsp`=pass; `cargo build --workspace`=pass; `git diff --check`=pass.
Guide audit: clean; no new libraries, no architecture drift.
Architecture: owning crates = solveig-ast for shared type pretty-printing,
solveig-driver for source-signature rendering and retained hover artifacts,
solveig-lsp for protocol-facing expectations. One-sentence responsibility
served = inferred/generated editor output now uses readable surface syntax
without changing checking semantics, while kind details remain available through
targeted binder hovers.
Type registry: unchanged.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
solveig-vm, solveig-lower, or VM heap allocation.
Next: R3 trivia ownership and node spans.

### 2026-07-30 — R5 DONE
Did: Completed the CST structural cleanup. The CST parse path now has a
session-free `parse_cst(FileId, &str)` API: lexer tokens carry spans/text only,
and real `Symbol` interning happens during CST-backed AST lowering. Split
`FunctionOrSignature` into `Signature` and `FunctionDef`, dropped empty
`ImportList` nodes, added structural `ParenExpr`/`ListExpr` nodes, and collapsed
single-child wrapper chains while keeping flat `OpChain` structure for infix
resolution. Moved the CST node arena to `la-arena`, added `text-size`
conversions on `Span`, updated semantic-token/hover token consumers, refreshed
all ten CST goldens, and added a focused regression test for session-free CST
parsing plus list/paren nodes.

Suites: run=pass (`cargo test --workspace`, includes golden run cases);
diag=pass (`cargo test --workspace`, includes diagnostics goldens);
unit=pass (`cargo test --workspace`); fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites: `cargo test -p solveig-syntax`=pass;
`cargo test --test cst_golden_runner`=pass; `cargo build --workspace`=pass;
`git diff --check`=pass.
Guide audit: clean; no unrelated refactors; CST wrapper collapse preserves
lossless reconstruction and token parent invariants.
Architecture: owning crates = solveig-syntax for CST structure and CST-to-AST
lowering boundary, solveig-driver for editor token consumers. One-sentence
responsibility served = syntax now exposes a less noisy, session-independent
CST suitable for formatter/editor structure while symbolized AST lowering
remains the compiler-facing layer.
Type registry: updated for span `TextRange` conversions, span-only token kinds,
`la-arena` CST storage, and typed `CstId`.
Libraries added: `la-arena` and `text-size` (LIBRARIES.md approved; see
DECISIONS.md #78).
Deviations: see DECISIONS.md #78 for keeping public `Span { start, end }` with
`TextRange` conversions during R5 instead of migrating every span field at once;
GC stress correctly recorded n/a because this did not touch solveig-vm,
solveig-lower, or VM heap allocation.
Next: R6 Names non-mutating during check; drop per-definition env clones.

### 2026-07-30 — R5 CORRECTION
Did: Corrected the spans-only CST boundary to match the detailed R5
specification. `Token` is now payload-free and `Copy`; `PosToken` is `Copy` and
stores a `TextRange`; literal cooking for `Int`, `Float`, `Char`, and `String`
moved from the lexer into CST-to-AST lowering with the existing parse-error
diagnostic text/spans preserved. Split the public syntax pipeline into
`lex(file, source)`, `parse(file, source, tokens) -> ParsedCst`, and
`lower(session, parsed, source) -> ParsedModule`; the compatibility
`parse_source` wrapper now lives in `solveig_syntax::lowering`, not the parser.
Moved the old AST-producing parser code into `lowering`, removed the optional
session/dummy-symbol path, removed the `S<T>` alias, and rewrote the parser as
a session-free CST event parser with only small parse facts for recovery
diagnostics. Split the new CST parser and the literal-cooking lowerer helpers
into small focused modules instead of leaving one oversized parser/lowerer
file behind. Added mechanical guard tests for `Token`/`PosToken: Copy` and for
lexing 10,000 identifiers without growing the session interner.

Suites: run=pass (`cargo test --workspace`) diag=pass
(`cargo test --workspace`) unit=pass (`cargo test --workspace`)
fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo test -p solveig-syntax`=pass;
`cargo build --workspace`=pass; `git diff --check`=pass; R5 mechanical grep
audit=pass (`intern` absent from lexer/parser paths, no optional `Session` in
`solveig-syntax`, no literal token payload patterns, no old dummy/`S<T>`
lowering leftovers).
Guide audit: clean; the parser no longer has alternate symbolized and
unsymbolized paths, the lowerer owns the only symbol/literal conversion
boundary, and the touched parser/lowering modules remain under the 700-line
module size limit.
Architecture: owning crate = solveig-syntax. One-sentence responsibility
served = syntax now cleanly separates tokenization, CST parsing, and AST
lowering so editor/formatter-facing CST work is independent of session state
while compiler-facing AST lowering remains symbolized.
Type registry: unchanged; existing token/CST rows still cover these narrowed
representations.
Libraries added: `text-size` is now a direct `solveig-syntax` dependency as
required by R5; `la-arena` was already present from the prior R5 work.
Deviations: none; GC stress correctly recorded n/a because this did not touch
solveig-vm, solveig-lower, or VM heap allocation.
Next: R6 Names non-mutating during check; drop per-definition env clones.

### 2026-08-01 — v5 PLAN REVISION (owner + reviewer, no code changed)
Did: Reviewed R1–R5. R1–R4 look sound. R5 met its stated acceptance criteria but
produced a **second parser** in `lowering/` (`AstLowerer` with a token cursor,
`checkpoint`/`restore`, event emission, and its own `parse_module_surface`), left
parent node spans not containing leading-comment children, and exposed three
public parse entry points where one is needed. Task **R5b** is added to repair
this before R6.
Phase order changed by owner decision to prioritise the VM:
`R → I → N → P → J → S → L → T → O`. Phases I and J rewritten in full detail
against verified code facts, including the correction that `Continuation` is
already a heterogeneous frame stack — so M3's separate `io_stack` is merged into
it rather than kept (task I1). CODE_GUIDE gains §1a, the name/verb consistency
rule, written from the `AstLowerer` defect.
See DECISIONS.md #66–#70.
Suites: not run (no code changed in this session).
Guide audit: n/a. Architecture: n/a. Type registry: n/a. Libraries added: none.
Next: **R5b**. Read SOLVEIG_REVIEW_3.md and PHASE_R_REPAIR.md §R5b in full
first; the required end state is expressed as greppable facts, not as prose.

### 2026-07-31 — R5b DONE
Did: Re-read the updated `plan_v3/` files with `STARTER_PROMPT.md` as the
authority, then repaired R5's lowering defect. `solveig-syntax` lowering is now
a `CstToAst` tree walk over existing CST nodes: no token cursor, no parser
events, no backtracking, no `cst: Option<_>`, and no lowerer-side CST id
allocation. The parser remains the only owner of parse decisions; lowering
interns and cooks literals from spans while reading structure from the CST.

Added builder-time CST span containment/order assertions and recomputed parent
spans from concrete token/trivia/diagnostic child spans. Documented comment
authority in `cst.rs`: tokens own reconstruction, attachment lists own
documentation ownership. Added the one-owner reconstruction/attachment test.
Pruned parser API visibility so production still enters through
`lowering::parse_source`; `parse` is crate-private and CST/events helpers are
test-only. Removed the production throwaway `Session::new()` in code-action
module scanning by passing the real `Session` and reusing an existing source-map
`FileId` when the scanned file is already known. Split the touched large files
back under the code-guide limit by moving CST rebuilding and do-block lowering
to focused submodules.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`;
`cargo test --test cst_golden_runner`; `cargo test -p solveig-syntax`)
Additional focused suites/audits: `cargo build --workspace`=pass;
`rg -n "fn parse_" crates/solveig-syntax/src/lowering`=empty;
`rg -n "checkpoint|restore|advance|peek_kind|current_kind|at_eof|start_node|finish_node|emit_remaining_tokens" crates/solveig-syntax/src/lowering crates/solveig-syntax/src/lowering.rs`=empty;
`rg -n "fn parse_module_surface" crates`=one hit in
`crates/solveig-syntax/src/parser/module.rs`; `Session::new()` audit=only tests
plus `Compilation` construction. CST golden changes are parent-containment span
updates, including trailing trivia containment and the malformed-file empty
placeholder no longer widening an `IfExpr` to `@0`; run/diagnostic/type/warning
behavior stayed byte-identical.
Naming check: clean. The lowerer type is `CstToAst`, its lowering methods use
`lower_*`, and the R5b greppable parser/cursor facts hold.
Guide audit: fixed clippy findings instead of suppressing them; touched
non-test modules are back under the 700-line guide limit; no duplicate parser,
position lookup, or SCC/kind-unifier work was added.
Architecture: owning crates = `solveig-syntax` and `solveig-driver`.
One-sentence responsibility served = syntax owns lossless CST construction and
CST-to-AST lowering, while driver orchestration/code-action scanning reuses the
retained session instead of manufacturing compiler state.
Type registry: unchanged; the only new files are private ownership splits of
existing CST rebuild and expression-lowering logic.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
`solveig-vm`, `solveig-lower`, or VM heap allocation.
Next: R6 `Names` becomes non-mutating during check; drop per-definition
`TypeCheckEnv` clones. Measure check time before and after as required by R6.

### 2026-08-03 — R6 DONE
Did: Split checker state so `Names` is borrowed read-only during module
checking and fresh type-variable display names are recorded in
`NameScratch`. The driver now merges that scratch into shared `Names` exactly
once after a module check succeeds; failed modules do not mutate global name
state. Replaced the per-definition `TypeCheckEnv` clone/reset loop with a
borrowed `ModuleTables<'a>` view for immutable APIs and a `CheckDelta` for the
only mutable module state: published function schemes plus the name scratch.

Kept typeclass behavior intact by checking overlap from borrowed instance
definitions and by disabling the current instance by `InstanceId` while
solving its superclass obligations instead of cloning/filtering a temporary
instance table. Added focused tests proving scratch allocation/rollback/merge
behavior and that `check_and_elab_module` returns scratch without mutating
`Names`. Grep audit confirms the old R6 patterns are gone from
`solveig-check` type inference and driver code; the remaining `env.clone()`
hits are in `data_kind_infer.rs` and `class_kind_infer.rs`, which R7 is
explicitly scheduled to repair.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo build --workspace`=pass;
`cargo test -p solveig-ast name_scratch_rolls_back_and_merges_tyvar_names`=pass;
`cargo test -p solveig-check module_check_returns_name_scratch_without_mutating_names`=pass;
`cargo check --workspace`=pass; R6 timing
`cargo test --test checking_granularity measured_2000_line_project_recheck_keeps_dirty_set_small -- --nocapture`:
before=66 ms p95, after=64 ms p95.
Naming check: clean. New helper names were audited with `rg`; each intentional
definition has one definition hit: `restore_func_scheme_placeholders`,
`overlaps_from_heads`, `instance_overlaps`, `with_delta`, `finish`,
`next_tyvar_id`, `NameScratch::from_names`, `NameScratch::merge_into`, plus
the two focused R6 tests.
Guide audit: clean; no per-definition environment clones remain in the
type-checker path, `ModuleTables<'a>` is a short-lived borrowed view permitted
by CODE_GUIDE §4, and no duplicate checker environment or instance-overlap
implementation was added.
Architecture: owning crates = `solveig-check`, `solveig-ast`, and
`solveig-driver`. One-sentence responsibility served = check owns inference
state and evidence solving, ast owns core identities plus pretty-printing data,
and driver orchestrates the single post-check merge of compiler-wide names.
Type registry: updated with `NameScratch`, `TypeCheckEnv`, `ModuleTables<'a>`,
and `CheckDelta`.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
`solveig-vm`, `solveig-lower`, or VM heap allocation.
Next: R7 one shared kind unifier (`ena`), while leaving the bidirectional type
checker ordered context alone.

### 2026-08-03 — R8 DONE
Did: Extracted the protocol-agnostic editor layer from `solveig-driver` into a
new `solveig-ide` crate. The driver now owns checking, running, source
overlays, and retained compiler snapshots only; `solveig-ide` derives hover,
navigation, completion, semantic tokens, inlay hints, code actions, signature
help, rename, document highlights, document links, syntax features, and source
DTOs from those snapshots through `CompilationIdeExt`; `solveig-lsp` now imports
editor facts from `solveig-ide` and keeps only protocol conversion and
publication. Added an IDE snapshot cache so robustness token sweeps and hover
paths do not rebuild expensive editor artifacts on every query.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: build=pass (`cargo build --workspace`);
focused robustness=pass (`cargo test --test lsp_robustness_api`, 24.76s);
driver package check=pass (`cargo check -p solveig-driver`);
R8 independence check=pass (`cargo test -p solveig-driver` after temporarily
removing `crates/solveig-ide` from workspace members, then restoring it);
driver editor-module grep=clean; `git diff --check`=pass.
Naming check: new production types are `CompilationSnapshot`,
`ModuleResolveErrors`, `CompilationIdeExt`, `CompilationArtifacts`, and
`IdeSnapshotCache`.
Guide audit: clean; tests were not weakened, editor behavior stays covered by
the existing API/LSP/robustness suites, and the cache was added to preserve
interactive performance while keeping the crate boundary real.
Architecture: owning crates = `solveig-driver`, `solveig-ide`, and
`solveig-lsp`. One-sentence responsibility served = driver owns compiler
snapshots and source/project state, `solveig-ide` owns protocol-agnostic editor
derivation, and LSP owns wire-protocol requests and responses.
Type registry: updated with the `solveig-ide` ownership rows, driver snapshot
types, and IDE artifact/cache ownership.
Libraries added: none.
Deviations: a small `solveig-ide` cache was added during the extraction because
the naive on-demand rebuild made the robustness sweep too slow and would have
made editor hover feel worse. GC stress correctly recorded n/a because this did
not touch `solveig-vm`, `solveig-lower`, or VM heap allocation.
Next: R9 one position-resolution path.

### 2026-08-03 — R9 DONE
Did: Added the CST-backed `solveig-ide::position` index and made positional
IDE features enter through one target path: `target_at` uses the retained CST
token, token parent, nearest AST-bearing `CstId`, and retained semantic facts.
Hover, definition, references, document highlights, rename, completion,
selection ranges, and signature help now route through `PositionTarget` and the
per-file `PositionIndex`; signature help retains source call-site entries in
the index instead of scanning checked trees per request.

Also fixed the concrete owner-reported edge cases that fell out of the unified
path: parenthesized left operands of `::` now hover on the group span, non-empty
and nested list bracket hovers keep their list type, generated do-block helpers
such as `thenM`/`bind` no longer become hover/definition/signature-help targets,
and do-block signature help resolves the written action (`printStr helpText`)
rather than the desugared helper. `tests/lsp_robustness_api.rs` hover snapshots
did not need output changes; the robustness sweep stayed green.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: build=pass (`cargo build --workspace`);
focused IDE APIs=pass (`cargo test --test navigation_api --test
completion_api --test editor_protocol_api --test hover_api --test
lsp_robustness_api`); `cargo check -p solveig-ide`=pass; R9 deleted-helper
grep=clean for `hover_token_at`, `HoverCandidate`,
`consider_hover_candidate`, `token_allows_semantic_hover`,
`token_allows_expression_fallback`, `empty_list_token_span`,
`is_atomic_source_span`, `DefCandidate`, `consider_def_candidate`,
`SignatureCandidate`, and `consider_signature_candidate`. The remaining
semantic-token `priority` field is the file-wide non-overlap selector for
semantic tokens, not the deleted positional hover/navigation scoring path.
Naming check: clean; new production names are `DefTarget`, `ModuleTarget`,
`LiteralTarget`, `TargetKind`, `PositionTarget`, `SignatureCallSite`,
`PositionFactContext`, and `PositionIndex`.
Guide audit: clean; no tests were weakened, no request-time re-lexing or
throwaway `Session` remains in positional IDE features, and generated checked
helpers are filtered by source-token/index construction rather than
feature-specific guards.
Architecture: owning crate = `solveig-ide`. One-sentence responsibility served
= the IDE crate owns protocol-agnostic editor position resolution and retained
editor indexes derived from compiler snapshots; LSP remains a DTO boundary.
Type registry: updated with the R9 position target/index/call-site rows.
Libraries added: none.
Deviations: The progress task label previously bundled async-lsp/snapshot
concurrency into R9, but the phase file assigns that work to R10; R9 was closed
as the one position-resolution path only, and the task list now reflects that.
GC stress correctly recorded n/a because this did not touch `solveig-vm`,
`solveig-lower`, or VM heap allocation.
Next: R10 IDE robustness: lazy artifacts, bounded token cache, honest
failures, tracing, and dependency hygiene.

### 2026-08-03 — R7 DONE
Did: Replaced the three local kind unifiers in data declaration inference,
signature inference, and typeclass kind inference with the single shared
`solveig-check::kind_unify::KindUnifier`. Added `ena` only in `solveig-check`
for kind union-find/path compression, moved `KindError` into the shared module,
and changed occurs-check diagnostics to carry `KindMetaId` until the diagnostic
boundary. Removed the duplicate `kind_subst` fields and the local
`fresh_meta`/`unify`/`occurs`/`bind_meta` copies. Left the bidirectional type
checker's ordered DK context untouched and added the required comment at
`solve_subtype_inner`.

Also fixed the R7 draft crash path seen as `zsh: killed` / LSP restart: class
resolution can seed sparse public `KindMetaId`s near `u32::MAX`, so the shared
unifier now maps sparse public metas to private dense `KindVar`s before handing
them to `ena`. Added a regression for `KindMetaId(u32::MAX)` so this cannot
quietly become a huge allocation again.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo test -p solveig-check`=pass;
`cargo test -p solveig-check kind_unifier`=pass; `cargo build --workspace`=pass;
`target/debug/solveig --project-root tests/golden/run/smoke_arith`=pass (`42`);
`target/debug/solveig --project-root examples/smoke_suite`=pass (`()`);
R7 grep audit shows only `kind_unify.rs` defines `fn unify` and no local
`fn occurs`, `fn bind_meta`, `fn fresh_meta`, or `kind_subst` remain in
`solveig-check`.
Naming check: clean; new production types `KindUnifier`, `KindVar`, and
`KindValue` are named for their kind-unification roles, and call-site methods
use kind-domain verbs.
Guide audit: clean; no tests were weakened, no duplicate kind algorithm remains,
and the type checker ordered-context guard was documented rather than replaced
with union-find.
Architecture: owning crate = `solveig-check`. One-sentence responsibility
served = checker-owned kind inference now has exactly one unification engine
shared by data declarations, signatures, and class declarations.
Type registry: updated with `KindUnifier`, `KindVar`, `KindValue`, and the
shared `KindError` ownership note.
Libraries added: `ena` (LIBRARIES.md approved for the R7 shared kind unifier;
see DECISIONS.md #71 and #72). It is not used in the type checker.
Deviations: R7's "ena handles the occurs check" sentence is not literally
implementable with Solveig's recursive `Kind` AST values; the single shared
unifier owns one private structural self-reference guard, and no caller owns a
duplicate occurs algorithm. GC stress correctly recorded n/a because this did
not touch `solveig-vm`, `solveig-lower`, or VM heap allocation.
Next: R8 extract `solveig-ide` from `solveig-driver`.

### 2026-08-03 — pre-R7 rich typed-hole diagnostics DONE
Did: Fixed the `Entry iVal ??` editor behavior by making hole hovers use the
same `HoleInfo` data as hole diagnostics instead of reconstructing a thin
expression hover from the checked tree. Hole hover Markdown now includes the
diagnostic headline, expected type, bindings in scope, and valid fill
suggestions such as `iVal`. Also fixed the incremental root cause behind
"works after restart" behavior for holes: modules that contain holes are
recorded as non-reusable in the per-compilation cache, so saving or rechecking
the same file regenerates the HOLE diagnostic, code actions, and rich hover
instead of reusing checked artifacts without replaying diagnostic side effects.
Added driver and LSP regressions for both constructor argument positions and
for save/recheck persistence.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo test --test hover_api
hole_diagnostics_and_hovers_survive_incremental_recheck`=pass; `cargo test -p
solveig-lsp hole_diagnostic_and_rich_hover_survive_save_recheck`=pass; `cargo
test --test hover_api
hover_on_second_map_constructor_lambda_hole_shows_fill_suggestions`=pass;
`cargo test --test hover_api
hover_on_hole_inside_map_constructor_lambda_uses_hole_type`=pass; `cargo test
-p solveig-lsp nested_constructor_hole_hover_uses_hole_range`=pass; `cargo
build --workspace`=pass.
Naming check: `rg -n "fn hole_hover_infos|fn hole_hover_info|fn
expr_hover_info" crates` returns one hit each.
Guide audit: clean; no tests were weakened, hole-specific behavior is retained
as typed editor facts, and cache reuse is disabled only for modules whose
diagnostics must be replayed.
Architecture: owning crates = `solveig-driver` and `solveig-lsp`.
One-sentence responsibility served = driver owns protocol-agnostic editor
facts and incremental cache reuse policy, while LSP owns protocol diagnostic
and hover publication.
Type registry: updated `IncrementalCache` to include the non-reusable module
set.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
`solveig-vm`, `solveig-lower`, or VM heap allocation.
Next: R7 one shared kind unifier (`ena`), while leaving the bidirectional type
checker ordered context alone.

### 2026-08-03 — pre-R7 typed-hole hover wording DONE
Did: Tightened the typed-hole hover UX after owner testing showed the hover
only displayed the expected type (`Int`), which made a hole look like an
ordinary expression hover. Corrected the model instead of faking a signature:
typed holes now publish as error-severity `HOLE` diagnostics, matching the fact
that holes abort compilation, and hole hover uses diagnostic-style Markdown
(`Unfilled hole`, expected type) rather than a Solveig signature block.
Ordinary expression, literal, declaration, list, and delimiter hovers remain
unchanged. Updated driver, code-action, diagnostic golden, and LSP regressions
so `??` and `_` holes must preserve exact hole ranges and surface as real
diagnostics.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo test --test hover_api
hover_on_typed_hole_uses_the_hole_span_and_type -- --nocapture`=pass;
`cargo test --test hover_api hover_on_hole_inside_map_constructor_lambda_uses_hole_type
-- --nocapture`=pass; `cargo test -p solveig-lsp hole -- --nocapture`=pass;
`cargo test --test diagnostics_golden_runner golden_diagnostic_cases --
--nocapture`=pass; `cargo test --test code_actions_api
typed_hole_actions_fill_suggested_constructor_and_recheck -- --nocapture`=pass;
`cargo test --test code_actions_api
missing_instance_method_action_inserts_typed_hole_stub -- --nocapture`=pass;
`cargo test --test hover_api -- --nocapture`=pass; `cargo test --test
lsp_robustness_api -- --nocapture`=pass; `cargo build --workspace`=pass;
manual stdio LSP probe against `target/debug/solveig lsp`=pass for both a
single-file hole and the smoke-suite `Entry ?? iVal` overlay, each publishing
`textDocument/publishDiagnostics` with `code=HOLE`, `severity=1`, and the
hole's exact range.
Naming check: clean; new helper `expr_hover_info` has one production
definition and names the payload it constructs.
Guide audit: clean; no test was weakened, and the code-action stub test now
asserts that the original missing-method error is fixed while the inserted
placeholder remains a real `HOLE` error until filled.
Architecture: owning crates = `solveig-check`, `solveig-driver`, and
`solveig-lsp`. One-sentence responsibility served = check owns hole
diagnostic severity, driver owns semantic hover payloads, and LSP owns protocol
hover/diagnostic publication.
Type registry: unchanged.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
`solveig-vm`, `solveig-lower`, or VM heap allocation.
Next: R7 one shared kind unifier (`ena`), while leaving the bidirectional type
checker ordered context alone.

### 2026-08-03 — pre-R7 nested typed-hole hover DONE
Did: Fixed the follow-up VS Code hole-hover bug where hovering `??` inside
`Entry ?? iVal` reported the surrounding partial application type instead of
the hole type. The checker was retaining application nodes with the function
span, so hover traversal pruned before reaching argument children. Split the
application inference ranges into an explicit checker-internal
`AppInferenceSpans` carrier: retained checked application nodes keep the full
application range for hover traversal, while non-function application
diagnostics still point at the function and argument ranges. Added driver and
LSP regressions for the exact smoke-suite `Entry ?? iVal` shape, and fixed the
diagnostics golden diff preview so a UTF-8 boundary inside a changed diagnostic
cannot panic the test harness.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo test --test diagnostics_golden_runner
golden_diagnostic_cases -- --nocapture`=pass; `cargo test --test hover_api
hover_on_hole_inside_map_constructor_lambda_uses_hole_type -- --nocapture`=pass;
`cargo test -p solveig-lsp nested_constructor_hole_hover_uses_hole_range --
--nocapture`=pass; `cargo test --test hover_api -- --nocapture`=pass;
`cargo test --test lsp_robustness_api -- --nocapture`=pass; `cargo test -p
solveig-lsp hole -- --nocapture`=pass; `cargo build --workspace`=pass.
Naming check: clean; new production type `AppInferenceSpans` is named for its
domain and keeps field names explicit.
Guide audit: clean; no test was weakened, no duplicate hover path was added,
and the span distinction is represented as data instead of a boolean or tuple.
Architecture: owning crates = `solveig-check`, `solveig-driver`, and
`solveig-lsp`. One-sentence responsibility served = check owns retained typed
expression ranges, driver owns protocol-agnostic hover classification, and LSP
owns protocol hover/diagnostic range publication.
Type registry: updated with `AppInferenceSpans`.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
`solveig-vm`, `solveig-lower`, or VM heap allocation.
Next: R7 one shared kind unifier (`ena`), while leaving the bidirectional type
checker ordered context alone.

### 2026-08-03 — pre-R7 hole diagnostics DONE
Did: Audited typed-hole behavior before starting R7 because the owner had seen
VS Code hover/diagnostic weirdness around holes. Confirmed `??` hole
diagnostics already publish through the LSP and the driver already retains
hole-only checked artifacts for hover/code actions. Found the plausible
remaining bug: expression `_` is accepted as a hole, but hover token policy
classified underscore as reference-only, blocking expression hover fallback.
Changed underscore to use the semantic hover token path and added regressions
for both hole spellings.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo test --test hover_api
hover_on_typed_hole_uses_the_hole_span_and_type`=pass;
`cargo test --test hover_api hover_on_underscore_hole_uses_the_hole_span_and_type`=pass;
`cargo test -p solveig-lsp hole -- --nocapture`=pass; `cargo build
--workspace`=pass; `git diff --check`=pass.
Naming check: n/a; no new production functions or types.
Guide audit: clean; the behavior change stays in driver-owned hover token
policy and LSP tests only.
Architecture: owning crates = `solveig-driver` and `solveig-lsp`.
One-sentence responsibility served = driver owns protocol-agnostic hover
classification, and LSP owns protocol diagnostic/hover range publication.
Type registry: unchanged.
Libraries added: none.
Deviations: none; GC stress correctly recorded n/a because this did not touch
`solveig-vm`, `solveig-lower`, or VM heap allocation.
Next: R7 one shared kind unifier (`ena`), while leaving the bidirectional type
checker ordered context alone.

### 2026-08-03 — R10 DONE
Did: Replaced the LSP backend with `async-lsp` and its re-exported LSP DTOs,
then moved request handling onto completed workspace snapshots. Open/change/save
notifications still update overlays, debounce checks, and use revision
cancellation, but hover/completion/navigation/semantic-token/code-action
requests now clone a published `WorkspaceSnapshot`, release the server lock,
and derive protocol DTOs from `solveig-ide::ProjectSnapshotView`. Editor checks
no longer run `verify_core`; IDE artifacts are computed lazily per request from
the retained checked snapshot.

Also removed fake semantic-token delta support and the unbounded result cache:
the server now advertises full-document tokens only. Collapsed LSP panic
recovery to one guarded boundary that logs via `tracing`, keeps previously
published diagnostics/snapshots on failure, and poisons the workspace so the
next check rebuilds `Compilation` from open overlays plus disk state. Added root
CLI tracing initialization for `solveig lsp`, writing to stderr and
`SOLVEIG_LSP_LOG` or the OS temp log path. Updated tests for the async-lsp
trait model, snapshot publication contract, full-only semantic tokens, and the
save-after-edit hover/code-action behavior.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=n/a: task did not
touch runtime cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo test -p solveig-lsp`=pass (25 tests);
`cargo clippy -p solveig -p solveig-lsp --all-targets -- -D warnings`=pass;
`cargo build --workspace`=pass; grep audit clean for live `tower_lsp`/
`tower-lsp`, fake semantic-token delta/cache names, `check(true)`,
`ensure_checked(true)`, and duplicate `catch_unwind` sites. The only live
`catch_unwind` is the shared R10 LSP guard.
Naming check: `rg -n "fn snapshot_response|fn check_workspaces|fn guarded|fn
panic_message|fn init_lsp_tracing|fn lsp_log_path|fn open_lsp_log_file|fn
lock_state|fn ready_response|fn publish_diagnostics|fn compilation_for|struct
ProjectSnapshotView|struct WorkspaceSnapshot|struct WorkspaceCheckPlan|struct
WorkspaceCheckOutcome|enum LspFailure" crates src` returns one production hit
for each.
Guide audit: clean; no tests were weakened, LSP remains a protocol boundary,
and editor facts stay protocol-agnostic in `solveig-ide`.
Architecture: owning crates = `solveig-lsp`, `solveig-ide`, and root `solveig`
CLI. One-sentence responsibility served = LSP owns protocol scheduling,
snapshot publication, failure policy, and DTO conversion; IDE owns
protocol-agnostic snapshot queries; the root CLI owns process-level LSP logging.
Type registry: updated with `ProjectSnapshotView`, `WorkspaceSnapshot`,
workspace check plan/outcome, and the private LSP panic marker.
Libraries added: `async-lsp`, `tracing`, and `tracing-subscriber`
(LIBRARIES.md approved / DECISIONS.md #73); direct `lsp-types` and
`tower-lsp` use removed from `solveig-lsp`, and `serde_json` plus Tokio
`test-util` are dev-dependencies only.
Deviations: see DECISIONS.md #73; semantic tokens are full-only until a real
per-URI delta algorithm is worth maintaining. GC stress correctly recorded n/a
because this did not touch `solveig-vm`, `solveig-lower`, or VM heap allocation.
Next: R11 test suite quality: insta, fuzz targets, missing coverage, and the
bounded-growth LSP edit test.

### 2026-08-04 — R11 IN PROGRESS
Did: Implemented the R11 test-suite quality pass. Added approved snapshot and
test helper dependencies (`insta`, `pretty_assertions`, `tempfile`) and a
separate `fuzz/` manifest with approved fuzz dependencies (`arbitrary` and
`libfuzzer-sys`). Migrated the existing run, diagnostics, CST, warning,
checker-type, and semantic-token golden runners to keep exact fixture files
while also emitting local `expected.snap` snapshots. Added whole-output warning
goldens, checker inferred-type goldens, an ambiguous-import shadowing run
golden, a semantic-token mid-edit fixture, parser lossless CST fuzzing, and a
valid-pipeline VM no-panic fuzz target.

Also applied the CODE_GUIDE §14 clippy configuration and cleaned the workspace
to satisfy `cargo clippy --workspace --all-targets -- -D warnings`. During the
LSP bounded-growth test, found that repeated document edits kept appending new
`SourceFileId`s; fixed that by adding `SourceMap::add_or_update_file` and
`Session::add_or_update_file`, then using the stable-by-path update path in the
driver project scanner.

Suites: run=pass (`cargo test --workspace`, includes golden run cases and
insta snapshots) diag=pass (`cargo test --workspace`, includes diagnostics
goldens and insta snapshots) unit=pass (`cargo test --workspace`)
fmt+clippy=pass (`cargo fmt --check`; `cargo clippy --workspace --all-targets
-- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=fail (literal
`SOLVEIG_GC_STRESS=1 cargo test --workspace -p solveig-vm` enumerated the root
integration goldens and was interrupted after several minutes in
`golden_run_cases`; package-scoped `SOLVEIG_GC_STRESS=1 cargo test -p
solveig-vm` passed 8 VM tests in 76.69s) cst-roundtrip=pass (`cargo test
--workspace`)
Additional focused suites/audits: `cargo check --manifest-path
fuzz/Cargo.toml`=pass; `cargo fmt --manifest-path fuzz/Cargo.toml --check`=pass;
`cargo test -p solveig-lsp
repeated_document_edits_keep_retained_lsp_state_bounded`=pass; no `*.snap.new`
files remain.
Naming check: new production names are explicit and responsibility-oriented:
`SourceMap::add_or_update_file`, `Session::add_or_update_file`,
`report_ice`, and `ice!`.
Guide audit: clippy policy is now configured at the workspace root; no local
let-generalization semantics were changed under this test-harness task.
Architecture: owning crates = `solveig-base`, `solveig-driver`, `solveig-lsp`,
root integration tests, and `fuzz/`. One-sentence responsibility served =
test infrastructure owns reproducible expected-output checks and fuzz entry
points; source/session own stable source-file identity across repeated editor
updates.
Type registry: unchanged; only production helper functions were added.
Libraries added: `insta`, `pretty_assertions`, `tempfile`, `arbitrary`, and
`libfuzzer-sys`, all approved in LIBRARIES.md for R11 test/fuzz usage.
Deviations: see DECISIONS.md #74 for the unresolved GC-stress command scope.
Next: Resolve DECISIONS.md #74 with the owner before marking R11 done.

### 2026-08-04 — R11 DONE
Did: Resolved the R11 GC-stress command-scope question with owner direction.
The required per-runtime-task stress command is now package-scoped:
`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`. Stress mode now collects at a
low fixed threshold of 256 allocations instead of every allocation, making it
practical as a separate task gate while still forcing many collections. The
explicit override `SOLVEIG_GC_THRESHOLD=1` remains available for deliberate
collect-at-every-allocation debugging. Updated STARTER_PROMPT.md,
PLAN_OVERVIEW.md, PHASE_M_RUNTIME_SAFETY.md, and PHASE_I_VM_CORE.md so the plan
matches the VM behavior.

Suites: run=pass (`cargo test --workspace`, includes golden run cases and
insta snapshots) diag=pass (`cargo test --workspace`, includes diagnostics
goldens and insta snapshots) unit=pass (`cargo test --workspace`)
fmt+clippy=pass (`cargo fmt --check`; `cargo clippy --workspace --all-targets
-- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 10 VM tests in 2.26s)
cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo check --manifest-path
fuzz/Cargo.toml`=pass; `cargo fmt --manifest-path fuzz/Cargo.toml --check`=pass.
Naming check: new production helper names remain unique and direct;
`initial_gc_threshold` and `next_gc_threshold_after_collection` each have one
production definition in `solveig-vm`.
Guide audit: clean; the change removes an impractical verification shape rather
than weakening required runtime coverage, and the old every-allocation mode is
still available with `SOLVEIG_GC_THRESHOLD=1`.
Architecture: owning crates = `solveig-vm` and `plan_v3` docs. One-sentence
responsibility served = VM owns heap accounting policy; the plan owns the
verification contract.
Type registry: unchanged; no production struct or enum added.
Libraries added: none in this follow-up.
Deviations: see DECISIONS.md #74 and #75; #75 resolves #74.
Next: Phase I VM core, starting with I1 unless the owner chooses another
runtime gate preparation step first.

### 2026-08-11 — OWNER REQUEST DONE
Did: Added Haskell-style top-level equation groups with pattern parameters.
The parser now accepts patterns in top-level function parameters, the resolver
groups adjacent equations by function name and arity, and grouped/pattern
functions resolve to one internal multi-pattern `TermExpr::Match`. The checker
uses the existing pattern checker plus multi-column exhaustiveness analysis;
lowering compiles the internal match into ordinary nested `case` expressions.

Also rewrote eligible Prelude top-level functions to use equation groups,
added diagnostics for arity mismatches, non-adjacent equations, and repeated
pattern binders, and extended IDE hovers/completions/semantic tokens so
equation patterns and equation bodies behave like case patterns. Refreshed CST
goldens whose plain function parameters now pass through the pattern parser.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 10 VM tests)
cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: new `equation_groups_api` integration tests
cover source-order fallthrough, typeclass constraints, nested list binders,
group diagnostics, and multi-argument exhaustiveness; hover tests assert exact
spans for constructors, pattern binders, wildcards, and body references.
Naming check: new public/helper names are responsibility-oriented:
`function_equation_group_indices`, `resolve_equation_group_body`,
`collect_function_group_local_hovers`, `collect_function_group_position_facts`,
and `collect_function_group_inlay_hints`.
Guide audit: clean; no tests were weakened, no duplicate parser or checker was
introduced, and new surface syntax is recorded in DECISIONS.md #76.
Architecture: owning crates = `solveig-syntax`, `solveig-resolve`,
`solveig-check`, `solveig-lower`, `solveig-ide`, and Prelude fixtures.
One-sentence responsibility served = syntax owns CST/AST construction,
resolve owns grouping and name binding, check owns typing/coverage, lower owns
runtime case compilation, and IDE owns source facts.
Type registry: updated with `MatchArm`, `LowerMatchRow`,
`LowerMatchBinding`, and `LowerMatchHead`.
Libraries added: none.
Deviations: class/default methods, lambda parameters, `let` patterns, and
`do` bind patterns remain explicit non-goals; see DECISIONS.md #76.
Next: review the equation-group commit, then continue with the next
owner-chosen Phase I/runtime step or a follow-up for `let` patterns.

### 2026-08-11 — OWNER FOLLOW-UP DONE
Did: Fixed editor handling for parenthesized operator definitions. Inferred
signature quick fixes now render symbolic value names with required
parentheses, so an operator definition receives `(++) : ...` rather than
`++ : ...`, while ordinary identifiers remain unchanged. Hover lookup now
indexes declaration tokens inside parenthesized operator names, so hovering the
operator token or surrounding parentheses reaches the same definition hover.

Also kept the owner's Prelude `++` addition in the working tree and refreshed
the affected type goldens so the new exported `prelude.list.++` is recorded.

Suites: run=pass (`cargo test --workspace`, includes golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`)
gc-stress=n/a: task did not touch runtime cst-roundtrip=pass
(`cargo test --workspace`)
Additional focused suites/audits: `cargo test --test code_actions_api
inferred_signature_action_parenthesizes_operator_definitions -- --nocapture`
=pass; `cargo test --test hover_api
hover_covers_parenthesized_operator_definitions_and_references -- --nocapture`
=pass; `git diff --check`=pass; no `*.snap.new` files remain.
Naming check: new helper `pretty_source_value_name` is the single shared
source-facing value-name formatter for these edits.
Guide audit: clean; no parser or resolver behavior was duplicated.
Architecture: owning crate = `solveig-ide`; Prelude and type goldens reflect
the owner's new `++` definition.
Type registry: unchanged; no production struct or enum added.
Libraries added: none.
Deviations: none.
Next: commit this editor polish together with the Prelude `++` addition if that
operator is intended to land now.

### 2026-08-11 — I1 DONE
Did: Replaced the separate `IoFrame`/`io_stack` mechanism with
`Continuation::IoBind`, keeping the current IO action in one documented
register. GC root enumeration and debug live-object checks now trace IO
continuations through the VM's single continuation stack. Measured the
pre-change and post-change `Continuation` layout at 40 bytes and added a const
size guard so `IoBind(Value)` cannot silently widen this hot type. Audited the
only closure-application boundary used by IO; dispatch completes before the IO
loop advances to the next action, so native stack depth remains constant.

Suites: run=pass (`cargo test --workspace`, including byte-identical golden run
cases and the million-step IO loop on a 2 MiB native stack) diag=pass (`cargo
test --workspace`, includes diagnostics goldens) unit=pass (`cargo test
--workspace`) fmt+clippy=pass (`cargo fmt --check`; `cargo clippy --workspace
--all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 10 VM tests)
cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo build --workspace`=pass; `cargo test
-p solveig-vm`=pass; `cargo test --test run_project_capture
million_step_io_loop_runs_on_small_native_stack -- --nocapture`=pass;
`rg -n "io_stack|IoFrame" crates/solveig-vm` returns no hits; no
`*.snap.new` files remain; `git diff --check`=pass.
Naming check: `call_value_for_result`, `mark_control`, and
`assert_control_live` each have one production definition in `solveig-vm`.
Guide audit: clean; no duplicate control mechanism or test was added, and the
existing million-step acceptance test was retained rather than copied.
Architecture: owning crate = `solveig-vm`, one-sentence responsibility served
= the VM owns interpreter control flow, continuation frames, GC roots, and IO
execution.
Type registry: updated by removing `IoFrame` and recording `IoBind` under the
single `Continuation` concept.
Libraries added: none.
Deviations: none.
Next: I2 split `Runtime` from `Process` and make interpreter stepping return
`StepOutcome`.

### 2026-08-11 — I2 DONE
Did: Replaced the combined VM owner with `Runtime` for bytecode, heap, globals,
post-startup immutable constructor caches, process arena, and run queue, plus
`Process` for instruction position, stacks, status, and reduction budget.
Interpreter execution now enters through the free
`run(&mut Runtime, &mut Process) -> StepOutcome` boundary. The active process is
taken out of its `la_arena::Arena` using a same-id allocation-free placeholder
for each step, avoiding interior mutability while keeping inactive processes
available to the collector.

Extended the single `Roots` implementation across the active process and every
arena process, including values retained in `ProcStatus::Finished`. Added
focused tests for scheduler-facing step outcomes/status and inactive-process GC
roots. Compiled entry points retain their borrowed public API by cloning the
bytecode once into the runtime-owned representation; freshly lowered programs
move in without cloning. Kept the current borrowed synchronous IO adapter until
I8 defines the real owned worker/request/completion subsystem.

Suites: run=pass (`cargo test --workspace`, including byte-identical golden run
cases and the million-step IO loop on a 2 MiB native stack) diag=pass (`cargo
test --workspace`, includes diagnostics goldens) unit=pass (`cargo test
--workspace`) fmt+clippy=pass (`cargo fmt --check`; `cargo clippy --workspace
--all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 12 VM tests)
cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo build --workspace`=pass; `cargo test
-p solveig-vm`=pass; `cargo clippy -p solveig-vm --all-targets -- -D
warnings`=pass; `cargo test --test run_project_capture
million_step_io_loop_runs_on_small_native_stack -- --nocapture`=pass;
`rg -n "struct Vm\\b|impl Vm\\b|Vm::" crates/solveig-vm/src` returns no hits; no
`*.snap.new` files remain; `git diff --check`=pass.
Naming check: the production `run`, `evaluate_entry`, `perform_process_io`,
`outcome_value`, and `collect_garbage` functions each have one definition;
the old test-only `run` helper was renamed `run_main` so the required I2 entry
point remains unique.
Guide audit: clean; the split uses one short-lived borrowed `Interpreter` view,
no `RefCell`, no duplicate runtime state, no empty IO abstraction, and no
program-proportional native recursion.
Architecture: owning crate = `solveig-vm`, one-sentence responsibility served
= the VM owns bytecode execution, process state, scheduling state, heap, GC,
and runtime builtins.
Type registry: updated with `ProcessId`, `Process`, `ProcStatus`, `BlockReason`,
`RequestId`, `GlobalIndex`, `StepOutcome`, the internal `Interpreter` view, and
`Runtime`.
Libraries added: `la-arena` (LIBRARIES.md approved for `solveig-vm`; see
DECISIONS.md #77).
Deviations: see DECISIONS.md #78; the owned `IoSubsystem` begins in I8 when its
worker pool/request/completion state exists, rather than as an empty I2 shell.
Next: I3 design the index-based copying-collector object layout in `docs/vm.md`
before changing heap representation.

### 2026-08-11 — I3 DONE
Did: Added `docs/vm.md` with the copying-collector design contract required
before implementation: a fixed index-based nursery range and non-moving old
range under one opaque `ObjId`, in-slot `HeapObject::Forwarded(ObjId)` entries,
the mutable root-rewriting algorithm, `ObjId` epoch semantics, generational
payload/byte arenas, the complete current write-barrier inventory, and I4's
collector invariants. Audited the current object and allocation paths and
recorded the rule that a rewritten temporary root must be reloaded after a
possible collection rather than continuing to use its stale Rust local copy.

Measured the current `aarch64-apple-darwin` layouts with rustc's
`-Zprint-type-sizes`: `HeapObject` and `Option<HeapObject>` are 48 bytes,
`IoAction` is 40, `Value` is 16, `ObjId` is 4, and `PayloadRef`/`ByteRef` are
16 each. The plan's `Data2` parenthetical was corrected: `PartialApp` and
`IoAction` determine the 48-byte slot, while `Data2` occupies 38 bytes.

Suites: run=pass (`cargo test --workspace`, including byte-identical golden run
cases) diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 12 VM tests)
cst-roundtrip=pass (`cargo test --workspace`)
Additional focused suites/audits: `cargo build --workspace`=pass;
`RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=/private/tmp/solveig-i3-layout2 cargo
rustc -p solveig-vm --lib -- -Zprint-type-sizes`=pass; tracked and untracked
diff whitespace checks=pass; no `*.snap.new` files remain.
Naming check: n/a; I3 added no production function or type definition.
Guide audit: clean; this task is the required design gate and made no runtime
code change, duplicate collector path, unsafe code, or out-of-scope cleanup.
Architecture: owning crate = `solveig-vm`; one-sentence responsibility served
= the VM owns heap representation, garbage collection, runtime values, and
interpreter safe points. The repository-level `docs/vm.md` records that public
runtime contract.
Type registry: updated the existing `HeapObject`, `ObjId`, `PayloadRef`, and
`ByteRef` rows with forwarding, relocation, and owner-relative arena semantics;
no production type was added yet.
Libraries added: none.
Deviations/discoveries: DECISIONS.md #79 records the measured 48-byte slot and
corrects which variants determine it; the locked uniform-slot design is
unchanged.
Next: I4 implement the fixed-slot nursery, copying minor collector,
generational payload/byte arenas, root rewriting, and the documented barrier
inventory, then verify the whole suite under GC stress.

### 2026-08-11 — I4 DONE
Did: Replaced the monolithic mark-sweep heap with the I3 layout: a fixed-slot,
bump-indexed nursery and a non-moving old generation. Minor collection copies
reachable nursery objects to old slots through in-slot `Forwarded(ObjId)`
entries, rewrites the single mutable `Roots` traversal, scans promoted objects
with an explicit worklist, and resets the object, payload, and byte nursery
arenas together. Major collection retains mark-sweep over old objects and
reuses both object and side-store holes. The collector remains entirely safe
Rust and keeps the debug post-collection reachable-heap walk.

Made every allocating interpreter path enter through the allocation-limit safe
point and audited locals that cross possible collection. Heap callees and bulk
builtin/IO inputs are published in `temporary_roots` and reloaded after
relocation. Centralized `GlobalSlot::Evaluated` publication as the only current
mutable publication site; ordinary heap objects remain immutable, so the
documented remembered-set insertion list is empty until J1 channels.

Added focused tests that force at least 20 minor collections and one major,
exercise multi-allocation builtins with relocatable roots, retain values in
inactive processes, and reclaim 500,000 short-lived objects. Added the
`generational_gc` run golden, which builds and folds 70,000 list nodes and
prints `2450035000`; all pre-existing golden outputs remain byte-identical.

Suites: run=pass (`cargo test --workspace`, including all golden run cases)
diag=pass (`cargo test --workspace`, includes diagnostics goldens) unit=pass
(`cargo test --workspace`, including 15 `solveig-vm` tests) fmt+clippy=pass
(`cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 15 VM tests)
cst-roundtrip=pass (`cargo test --workspace`).
Additional focused suites/audits: `cargo build --workspace`=pass;
`cargo test -p solveig-vm`=pass; `cargo clippy -p solveig-vm --all-targets --
-D warnings`=pass; `SOLVEIG_GC_THRESHOLD=1 cargo test -p solveig-vm
vm::tests::bulk_builtin_allocation_keeps_roots_relocatable -- --exact`=pass;
all production `heap.alloc` sites audited against a preceding safe point;
`git diff --check`=pass; no `*.snap.new` files remain.
Benchmark: cached debug-build `gc_reclaims_short_lived_objects` (500,000
short-lived cons allocations) moved from a pre-I4 0.20 s test / 0.28 s real
run to post-I4 runs of 0.19/0.28, 0.18/0.25, and 0.18/0.23 s; the post median
is 0.18 s test / 0.25 s real (about 10%/11% lower). This is the requested I4
allocation signal; O1 remains responsible for a rigorous benchmark harness.
Naming check: `collect_minor`, `collect_major`, `evacuate_value`,
`copy_object_side_payloads`, `rewrite_promoted_object`, `publish_global`, and
the major-threshold helpers each have one production definition.
Guide audit: clean; no duplicate collector, raw pointer, `unsafe`, interior
mutability, bare panic, new suppression, or out-of-scope cleanup was added.
Architecture: owning crate = `solveig-vm`; one-sentence responsibility served
= the VM owns heap representation, garbage collection, runtime values, root
enumeration, and interpreter allocation safe points.
Type registry: updated the existing `Roots` row for mutable relocation and
marking; I4 added a variant to the already-registered `HeapObject`, not a new
production struct or enum.
Libraries added: none. The collector is Solveig-specific runtime domain logic
and uses existing standard-library slot vectors; `gc-arena` remains rejected
by the locked Phase I design.
Deviations/discoveries: DECISIONS.md #80 supersedes decision #75's major-
threshold override to prevent quadratic collect-at-every-allocation debugging.
DECISIONS.md #81 records and repairs the Phase I tracker omission: blackholing
is I5 and the remaining tasks are I6–I10, matching `PHASE_I_VM_CORE.md`.
Next: I5 blackhole global thunks, including waiter wakeup, owner-failure
propagation, and genuine-cycle errors.

### 2026-08-11 — I5 DONE
Did: Replaced the unowned `GlobalSlot::Evaluating` marker with the complete
global-thunk lifecycle: unevaluated chunk, eager blackhole with a typed
`ProcessId` owner and FIFO waiter list, evaluated value, or cached
`RuntimeError`. A process that reaches another owner’s blackhole now records
`Blocked(Blackhole(GlobalIndex))` and returns `StepOutcome::Blocked` at the
existing `LoadGlobal` continuation point. Successful publication pushes the
value into every waiter, marks each runnable, and appends them to the runtime
run queue in arrival order. Same-owner re-entry remains a genuine cyclic-global
`RuntimeError`, never a panic.

Centralized process-outcome recording so owner failure is handled before
continuation cleanup. The runtime uses the existing `PublishGlobalThen*`
frames as its sole ownership record, caches the failure in every owned global,
and propagates it transitively through failed waiters that own outer globals.
This avoids both deadlock and a duplicate per-process blackhole stack. IO
interpreter results can now carry scheduler-facing blocked/failed outcomes;
blocked state is preserved, while terminal continuation cleanup occurs only
after failure propagation.

Added focused VM tests for two FIFO waiters blocking and resuming through real
bytecode dispatch, transitive owner-failure propagation, and same-owner cycle
detection with cached failure. The existing integration test still reports the
same cyclic-global runtime error for `main.left`, and every pre-existing golden
run output remains byte-identical. Documented the blackhole state machine and its
interaction with the GC root/write-barrier inventory in `docs/vm.md`, citing
Marlow, Peyton Jones, and Singh, “Runtime Support for Multicore Haskell” (ICFP
2009), sections 8 and 8.1, at `start_global_eval`.

Suites: run=pass (`cargo test --workspace`, including byte-identical golden run
cases) diag=pass (`cargo test --workspace`, includes diagnostics goldens)
unit=pass (`cargo test --workspace`, including 18 `solveig-vm` tests)
fmt+clippy=pass (`cargo fmt --check`; `cargo clippy --workspace --all-targets
-- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 18 VM tests)
cst-roundtrip=pass (`cargo test --workspace`).
Additional focused suites/audits: `cargo build --workspace`=pass; `cargo test
-p solveig-vm`=pass; `cargo clippy -p solveig-vm --all-targets -- -D
warnings`=pass; `git diff --check`=pass; no `*.snap.new` files remain.
Naming check: `record_process_outcome`, `fail_owned_blackholes`,
`owned_globals`, `start_global_eval`, and `publish_global` each have one
production definition; `GlobalSlot` and `GlobalEval` each have one definition.
Guide audit: clean; exhaustive state matches cover every global/process case,
no sentinel value, duplicate ownership stack, new `unsafe`, interior
mutability, bare panic, suppression, or out-of-scope cleanup was added.
Architecture: owning crate = `solveig-vm`; one-sentence responsibility served
= the VM owns global thunk evaluation, processes, scheduler-facing stop
reasons, runtime errors, and continuation state.
Type registry: added the existing-now-expanded `GlobalSlot` lifecycle and the
internal `GlobalEval` transition result, with distinct invariants.
Libraries added: none. Blackholing is Solveig-specific VM state-machine logic
and uses the existing arena and FIFO queue.
Deviations/discoveries: DECISIONS.md #82 records cached failure and transitive
propagation through the single continuation-stack ownership record.
Next: I6 define one allocation-safe-point path for reductions, GC rendezvous,
future interruption/debugger delivery, and deterministic scheduling; add
`SOLVEIG_REDUCTIONS` and `SOLVEIG_SCHED_DETERMINISTIC` behavior and tests.

### 2026-08-11 — I6 DONE
Did: Made `Interpreter::safe_point` the sole runtime boundary for consuming a
process reduction and admitting collection. Calls, taken backward jumps, and
allocation paths all reach it. The reduction that exhausts a quantum completes
its current bytecode instruction or atomic native builtin before `run` returns
`StepOutcome::Yielded`, leaving the PC at the next instruction and every heap
result in the documented root set. Resuming replenishes the process budget;
yielded processes become runnable and rejoin the strict FIFO queue at the back.

Added `SOLVEIG_REDUCTIONS=<positive u32>` with a measured default of 4,096.
The five-million-call tail-loop fixture took 1.54 seconds at budgets 4,096,
65,536, and `u32::MAX`; budget 256 also took 1.54 seconds but crossed the
scheduler boundary sixteen times as often. Recorded the smallest no-regression
candidate in DECISIONS.md #83. The sole I6 queue policy is deterministic FIFO,
so `SOLVEIG_SCHED_DETERMINISTIC=1` explicitly pins an already-idempotent policy;
tests use that same fixed-budget ordering without sleeps or wall-clock checks.

Preserved IO-machine state across preemption: a callback in progress leaves
`io_current` empty and its bytecode continuations walkable, resumes dispatch on
the next quantum, then republishes the resulting IO action. Public
single-process entry points transparently continue through yields, preserving
all pre-I6 observable behavior. Added focused tests for call resumption,
allocation result rooting, backward-jump restart state, FIFO yielded-process
order, and IO callback resumption. A forced one-reduction run passes all 23 VM
tests and the million-step IO loop on its deliberately small native stack.

Suites: run=pass (`cargo test --workspace`, all golden run outputs
byte-identical) diag=pass (`cargo test --workspace`, diagnostics goldens)
unit=pass (`cargo test --workspace`, including 23 `solveig-vm` tests)
fmt+clippy=pass (`cargo fmt --check`; `cargo clippy --workspace --all-targets
-- -D warnings`)
        core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 23 VM tests)
cst-roundtrip=pass (`cargo test --workspace`).
Additional focused suites/audits: `cargo build --workspace`=pass;
`cargo test -p solveig-vm`=pass; `SOLVEIG_REDUCTIONS=1 cargo test -p
solveig-vm`=pass; `SOLVEIG_REDUCTIONS=1 cargo test --test
run_project_capture million_step_io_loop_runs_on_small_native_stack --
--nocapture`=pass; focused clippy=pass; `git diff --check`=pass; no
`*.snap.new` files remain. Naming check: `safe_point` and
`reduction_budget_from_env` each have one production definition; `maybe_gc` has
none. Guide audit: clean; no second polling path, new `unsafe`, interior
mutability, bare panic, suppression, speculative scheduler abstraction, or
out-of-scope cleanup was added. Production VM modules remain at or below the
700-line hard limit.
Architecture: owning crate = `solveig-vm`; one-sentence responsibility served
= the VM owns interpreter execution, process budgets, scheduler-facing stop
reasons, run-queue state, and collection.
Type registry: updated the existing `Process` invariant for its resumable
safe-point budget; no new type was added.
Libraries added: none. Preemption is Solveig-specific interpreter and process
state-machine logic built on the existing FIFO queue.
Deviations/discoveries: DECISIONS.md #83 closes decision #39's deferred default
budget and records why native builtins finish atomically before yielding.
Next: I7 implement the single-OS-thread scheduler loop and `spawn`, including
locked main-thread exit/failure semantics and deterministic interleaving tests.

### 2026-08-11 — I7 DONE
Did: Added the single-OS-thread FIFO scheduler in `solveig-vm`. Runnable
processes are popped from the front and run through the existing resumable IO
machine to `StepOutcome`; yielded processes rejoin at the back, blocked
processes remain parked, and finished/failed non-main processes retire. Main
completion returns immediately and drops the runtime, killing all remaining
threads. Main failure terminates with its `RuntimeError`; non-main failure is
reported as `thread <id> failed: <error>` through a distinct stderr stream and
does not terminate main.

Added the inert `spawn : IO () -> IO ThreadId` builtin across the compiler
primitive API, Prelude wrapper, heap action, GC traversal, and IO machine.
`ThreadId` is an opaque primitive type represented by `Value::ThreadId(u32)`;
its payload mirrors the dense process-arena identity but the language exports
no constructor, conversion, equality instance, or numeric operations.
`IoEvalResult` now captures stderr separately while streaming execution writes
non-main failures to host stderr. DECISIONS.md #84 records this boundary.

Added deterministic goldens for exact two-worker interleaving, pure-spinner
fairness, nested spawn, main-exit cancellation, main failure, and non-main
failure reporting. A VM test schedules and completes 10,000 child processes.
All pre-I7 run goldens remain byte-identical; the two checker API goldens gained
only the intentional public and primitive `spawn` schemes. Expanded
`docs/vm.md` with scheduler, thread identity, and locked program-lifetime
semantics, citing Concurrent Haskell and the AOSA GHC runtime chapter.

Suites: run=pass (`cargo test --workspace`, including all old and new run
goldens) diag=pass (`cargo test --workspace`, diagnostics goldens) unit=pass
(`cargo test --workspace`, including 24 `solveig-vm` tests) fmt+clippy=pass
(`cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`)
core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 24 VM tests)
cst-roundtrip=pass (`cargo test --workspace`).
Additional focused suites/audits: `cargo build --workspace`=pass; focused
golden scheduler suite=pass; `git diff --check`=pass; no `*.snap.new` files
remain. Naming check: `schedule_io`, `spawn_io_process`,
`allocate_process_in`, `BUILTIN_SPAWN`, and `PrimTys::thread_id` each have one
production definition. Guide audit: clean; no second safe-point path, new
`unsafe`, interior mutability, bare panic, suppression, duplicate process
identity type, or out-of-scope cleanup was added. All production VM modules
remain at or below the 700-line hard limit.
Architecture: owning crate = `solveig-vm`; one-sentence responsibility served
= the VM owns processes, the FIFO scheduler, builtin execution, runtime IO
actions, and `RuntimeError`; AST/driver/resolver changes only publish the
compiler-known primitive type and builtin boundary.
Type registry: added the opaque language/runtime thread handle and the internal
scheduler; expanded the existing IO-action invariant for `Spawn` rooting.
Libraries added: none. The existing arena, FIFO queue, process state, and IO
stream adapter fully express I7; adding a channel before I8 has worker
completions would create an empty abstraction.
Deviations/discoveries: DECISIONS.md #84 records the opaque `ThreadId` payload
and separate stderr capture. The low-reduction failure golden uses explicit
`bindIO` so the failing pure computation is constructed by the child callback,
not eagerly while main constructs the action passed to `spawn`.
Next: I8 move blocking IO onto a small worker pool, add request/completion
tables and scheduler wakeups, allocate worker results on the scheduler thread,
and distinguish completion waiting from true deadlock.

### 2026-08-11 — I8 DONE
Did: Moved blocking terminal and file operations off the single scheduler
thread into a four-thread scoped worker pool owned by `solveig-vm`'s
`IoSubsystem`. An IO action now resolves its operands to owned Rust data,
submits a typed request, records `Blocked(Io(RequestId))`, and leaves the run
queue. Workers return only plain Rust strings, unit, and contextual
`io::Error`s; the scheduler verifies the request/process association, wakes the
process, and performs heap-string allocation on that scheduler thread at the
existing allocation safe point. Completed request-table slots are reused.

Used one FIFO standard-library `mpsc` request queue per worker and one shared
completion channel. Terminal reads/writes route through worker zero to preserve
observable stream order, while file operations round-robin across the other
three workers. The scheduler drains ready completions before selecting work,
blocks on the receiver when requests are outstanding, and reports `all threads
are blocked forever` when the empty run queue has no external completion that
can make progress. No timer or sleep is involved.

Added VM tests for completion wakeup, true deadlock, and—using a gated reader
with no timing assertion—running another process while `readLine` is genuinely
blocked in a worker. Added the `spawn_blocking_io` user golden, which replaces
synthetic CPU delay with real IO scheduling. I8's new scheduling opportunity
also intentionally changes `spawn_main_exit`: the child output submitted while
main's output was blocked completes before main resumes and finishes. This is
authorized because Phase I declares only I1–I6 byte-preserving and I8 requires
the scheduler to continue during blocking IO; the locked main-exit rule still
kills work that has not already performed its effect.

Suites: run=pass (`cargo test --workspace`, including all old and new run
goldens) diag=pass (`cargo test --workspace`, diagnostics goldens) unit=pass
(`cargo test --workspace`, including 27 `solveig-vm` tests) fmt+clippy=pass
(`cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`)
core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 27 VM tests)
cst-roundtrip=pass (`cargo test --workspace`).
Additional focused suites/audits: `cargo build --workspace`=pass;
`cargo test -p solveig-vm`=pass; focused stream-backed IO test=pass; full golden
runner=pass; `git diff --check`=pass; no `*.snap.new` files remain. Naming
check: every new production function has one definition after distinguishing
worker host calls from the existing builtin constructors. Guide audit: clean;
no second safe-point path, new `unsafe`, `Arc`, global mutable state, bare
panic, suppression, heap synchronization, or out-of-scope cleanup was added.
All production VM modules remain at or below the 700-line hard limit.
Architecture: owning crate = `solveig-vm`; one-sentence responsibility served
= the VM owns processes, scheduler state, runtime IO execution, worker
request/completion transport, heap conversion, and `RuntimeError`; the driver
only supplies `Send` host streams.
Type registry: updated `Process`, `RequestId`, and `Runtime`; added the internal
IO subsystem, worker request, and completion representations.
Libraries added: none. Per-worker `std::sync::mpsc` queues need no receiver
selection at I8; Phase J timers are the first point that may require
`crossbeam-channel`.
Deviations/discoveries: DECISIONS.md #85 records the scoped-worker topology,
deterministic terminal routing, request-slot reuse, no-package choice, host-call
shutdown boundary, and authorized `spawn_main_exit` output ordering change.
Next: I9 preserve debugger forward compatibility: keep bytecode-offset to
source-span metadata always available, audit walkable frame boundaries, prove
processes stop at the one safe-point path with inspectable stacks, and write
`docs/debugging-hooks.md`; no DAP implementation.

### 2026-08-11 — I9 DONE
Did: Preserved checked source identity through lowering and closure conversion
with `IRExpr::Located(FileSpan, ...)` and `CCExpr::Located(FileSpan, ...)`.
The driver pairs each checked byte range with its defining module's `FileId`;
bytecode lowering carries the most specific enclosing location while emitting.
Every `Chunk` now owns an always-built `source_spans` table with exactly one
`Option<FileSpan>` row per instruction offset. `None` explicitly represents
synthetic code, and `Chunk::source_span` provides the lookup boundary.

Added `ProcessFrame` and `Process::frames()`, a read-only current-to-oldest
caller walk over the current bytecode frame plus `CallerFrame` and
`PublishGlobalThenResume` continuations. A low-reduction regression inspects
that walk after every yielded safe-point stop and verifies each resume PC,
chunk, and frame base. Added lowering tests for source retention across checked
lowering and top-level lambda lifting, plus a bytecode test proving nested
operand and operation spans reach the correct offsets.

Wrote `docs/debugging-hooks.md` to lock the permanent source table, resume-PC
semantics, safe inspection boundary, continuation-to-frame mapping, relocatable
heap-value caveat, and future DAP requirements. It records the deliberate
limitation that tail calls reuse the current frame: an eliminated logical tail
call cannot be displayed or stepped out through without future metadata or a
debug mode. No breakpoint, stepping, pause-request, snapshot, or DAP transport
code was added.

Suites: run=pass (`cargo test --workspace`, including all run goldens)
diag=pass (`cargo test --workspace`, diagnostics goldens) unit=pass
(`cargo test --workspace`, including 28 `solveig-vm` and 2 `solveig-lower`
tests) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 28 VM tests)
cst-roundtrip=pass (`cargo test --workspace`).
Additional focused suites/audits: `cargo build --workspace`=pass;
`cargo test -p solveig-vm`=pass; `cargo test -p solveig-lower`=pass;
`git diff --check`=pass; no `*.snap.new` files remain. The construction audit
found `ChunkBuilder::finish` is the sole production `Chunk` constructor and it
asserts table/code length equality. Guide audit: clean; no second safe-point,
frame stack, source-position resolver, `unsafe`, global mutable state, lint
suppression, or out-of-scope cleanup was added.
Architecture: owning crates = `solveig-lower`, `solveig-vm`, and the existing
driver orchestration boundary; one-sentence responsibility served = lowering
preserves checked source metadata, the VM owns bytecode/debuggable process
state, and the driver only pairs module identity with its source file.
Type registry: expanded `IRExpr`, `CCExpr`, and bytecode `Chunk`; added the
read-only runtime `ProcessFrame` view.
Libraries added: none. Source metadata and frame iteration use existing
`FileSpan`, `Rc`, `Vec`, and continuation state.
Deviations/discoveries: DECISIONS.md #86 records location propagation instead
of bytecode reconstruction, explicit synthetic rows, the read-only frame walk,
and the tail-call stepping limitation.
Next: I10 expand `docs/vm.md` into the complete Phase I VM guide, covering
bytecode semantics, frame layout, GC invariants, scheduler/process states,
blocking IO, debugging hooks, and the audit checklist without changing runtime
behavior.

### 2026-08-11 — I10 DONE — PHASE I COMPLETE
Did: Expanded `docs/vm.md` from the I3/I4 collector design into the complete
Phase I runtime contract. Added the closure-IR-to-bytecode path and instruction
groups; `Value` and every `HeapObject` representation; strict eval/apply,
partial application, constructor application, slot/frame layout, normal and
tail calls; all five `Continuation` variants and the single-stack rule; the
`Runtime`/`Process`/short-lived `Interpreter` ownership split; the free `run`
boundary and `StepOutcome` transitions; inert `IoAction` sequencing and worker
result conversion. Retained and audited the existing generational layout,
forwarding, `ObjId`, side-store, root-set, write-barrier, blackhole, safe-point,
scheduler, spawn, lifetime, worker, deadlock, and debugger-hook sections.

Added a contributor contract grouped by execution/control, roots/allocation,
collector invariants, scheduling/blocking/stopping, and mandatory runtime
verification. The Phase I exit audit confirms one `Continuation` stack,
`io_stack`/`IoFrame` absent from `solveig-vm`, free `scheduler::run` returning
`StepOutcome`, index-based generational GC, blackhole owner-failure handling,
preemption/FIFO spawn/IO offload/deadlock behavior, and both `docs/vm.md` and
`docs/debugging-hooks.md` present. No runtime code or observable behavior
changed.

Suites: run=pass (`cargo test --workspace`, all run goldens byte-identical)
diag=pass (`cargo test --workspace`, diagnostics goldens) unit=pass
(`cargo test --workspace`, including 28 `solveig-vm` tests) fmt+clippy=pass
(`cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`)
core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 28 VM tests)
cst-roundtrip=pass (`cargo test --workspace`).
Additional focused suites/audits: `cargo build --workspace`=pass;
`git diff --check`=pass; no golden or snapshot files changed. Guide audit:
clean; the tracked diff is documentation-only, adds no duplicate algorithm,
type, safe point, control stack, suppression, or out-of-scope cleanup.
Architecture: owning artifact = repository `docs/vm.md`; one-sentence
responsibility served = it documents the contracts of `solveig-vm`, whose
crate owns bytecode, interpreter, heap/collector, processes, scheduler, and
builtins, without moving implementation responsibility into the driver.
Type registry: unchanged; I10 adds, removes, and unifies no compiler/VM type.
Libraries added: none; this is documentation of existing Solveig-specific
runtime machinery.
Deviations/discoveries: none; the implementation matches the I10 deliverable
and Phase I exit criteria, so DECISIONS.md is unchanged.
Next: N1 define and implement the REPL evaluation model: one retained
`Compilation` plus one retained `Runtime`, expression/definition/import/command
input forms, synthetic-module accumulation with lexical redefinition
shadowing, and parser-driven multi-line completeness.

### 2026-08-11 — P1 DONE
Did: Added the canonical constructor-less declaration form `data Never`; the
existing surface/core data representations, resolver, and kind inference
already supported an empty constructor vector. Removed the exhaustiveness
matrix's empty-matrix shortcut so the existing constructor-signature rule can
prove an empty data type has no witnesses while ordinary inhabited types still
produce their missing constructors. Added bidirectional checking for an empty
`case` when an expected result type is available: the scrutinee is inferred,
normal exhaustiveness decides whether the elimination is valid, and inference
without an expected result continues to report the existing empty-case error.

Added syntax/lowering coverage for `data Never`, checker regressions proving
that zero arms cover `Never` but not `Bool`, and an end-to-end project fixture
whose annotated `Never -> Int` eliminator checks. No explicit-brace grammar was
introduced; the plan's `case ... of {}` notation is represented by Solveig's
existing empty layout block.

Suites: run=pass (`cargo test --workspace --quiet`, exit 0; all run goldens
unchanged) diag=pass (workspace suite; diagnostics goldens unchanged)
unit=pass (workspace suite, including syntax, exhaustiveness, and end-to-end
P1 regressions) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace --quiet`) gc-stress=n/a (P1 touched neither
`solveig-vm` nor `solveig-lower` and allocates no VM heap objects)
cst-roundtrip=pass (`cargo test --workspace --quiet`).
Additional audits: `cargo build --workspace`=pass; `git diff --check`=pass;
no golden or snapshot files changed. Guide audit: clean; no duplicate
algorithm, stored type, lint suppression, panic path, global mutable state, or
out-of-scope cleanup was added.
Architecture: owning crates = `solveig-syntax` and `solveig-check`;
one-sentence responsibilities served = syntax turns the new declaration text
into the existing surface AST, while the checker owns bidirectional typing and
exhaustiveness for empty elimination.
Type registry: unchanged; P1 adds no struct or enum.
Libraries added: none. This is Solveig-specific parser and exhaustiveness logic
and reuses the existing data representation and Maranget checker.
Deviations/discoveries: the agreed phase reorder is recorded in DECISIONS.md
#87; P1 itself required no further deviation or open design decision.
Next: P2 make `IO` kind `* -> * -> *`, update compiler/main expectations, and
add the VM typed-failure representation so `bind` short-circuits without
unwinding.

### 2026-08-11 — P2 DONE
Did: Changed the compiler primitive `IO` constructor from kind `* -> *` to
`* -> * -> *`, updated compiler builtin schemes and the prelude bridge to carry
one error type consistently through `pureIO`, `bindIO`, primitive effects,
`spawn`, and the `Functor`/`Applicative`/`Monad` instances, and changed entry
classification to recognize a fully applied `IO e a`. Migrated executable
fixtures and their type expectations to the temporary concrete `IO () a`
bridge authorized for P2; the run outputs themselves remain unchanged.

Added `IoAction::Fail(Value)` as the VM representation of a typed failure.
The IO interpreter now returns that inert failure action immediately, clearing
pending bind continuations without applying them and without using
`RuntimeError` or defect unwinding. Added all three collector paths for the
failure payload (minor rewrite, major mark, and debug live-object walk), plus a
regression that forces collection, proves the heap error value survives, and
uses an invalid continuation to prove bind did not invoke it. Updated
`docs/vm.md` and the existing `IoAction` registry row with this runtime
contract.

Suites: run=pass (`cargo test --workspace`, exit 0; all run goldens retain
their output) diag=pass (workspace suite; diagnostic goldens pass) unit=pass
(`cargo test --workspace`, including 29 `solveig-vm` tests and the new typed
failure regression) fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, all 29 VM tests)
cst-roundtrip=pass (`cargo test --workspace`). Additional audits:
`cargo build --workspace`=pass; `git diff --check`=pass; no `.snap.new` files
remain. P2-authorized source/type/CST goldens changed for the binary `IO`
constructor; observable run output did not.

Guide audit: clean; no duplicate algorithm, stored type, unsafe code, lint
suppression, global mutable state, panic path, or out-of-scope cleanup was
added. Architecture: owning crates = `solveig-ast`, `solveig-driver`, and
`solveig-vm`; one-sentence responsibilities served = the AST tables own the
primitive type constructor and kind, the driver owns compiler builtin schemes
and entry classification, and the VM owns IO action execution and tracing.
The IDE change updates only its isolated primitive-kind fixture. Type registry:
updated the existing `IoAction` row for `Fail(Value)`; no new struct or enum was
introduced. Libraries added: none; this is Solveig-specific kind/type/runtime
domain logic and reuses the existing `Kind`, `Ty`, `Value`, continuation, and
collector machinery.

Deviations/discoveries: DECISIONS.md #88 records the phase boundary. P2 leaves
the current primitives polymorphic in an abstract error type and executable
fixtures instantiate it as `()` because no source builtin constructs a typed
failure yet. Host IO failures remain `RuntimeError` until P3 introduces the
closed `IOError` ADT and maps every failing primitive into it; P3 must also
replace the temporary fixture annotations with `Task` or accurate
`IO Never a`/`IO IOError a` signatures.
Next: P3 define the closed `IOError` ADT and `Task` alias, give every primitive
its final `Never` or `IOError` signature, convert host IO failures into typed
values, implement `catchError`, `mapError`, `orElse`, and
`bracket`/`finally`, then migrate every example, document, and golden from the
P2 bridge to the final public API.

### 2026-08-11 — P3 DONE
Did: Added the closed Prelude `IOError` ADT with distinct stdout, stdin, read,
write, and append constructors, plus `type Task a = IO IOError a`. Added the
final primitive and public schemes for `failIO`, `catchError`, `mapError`,
`orElse`, `finally`, and `bracket`; terminal and file primitives now expose
their real `IOError` channel. Contextually infallible `pureIO`, `getArgs`, and
the parent side of `spawn` quantify their error parameter, while `spawn` keeps
the child and parent error channels independent.

Extended the one VM continuation stack with typed-error handling and cleanup
frames. Typed failures skip binds, enter the nearest handler, execute pending
cleanup after success or failure, restore the saved outcome after successful
cleanup, and let cleanup failure replace that outcome. Worker-thread host IO
failures are converted on the scheduler thread into the matching heap-allocated
`IOError`; an error becomes `RuntimeError` only if it escapes the process IO
boundary. Added GC tracing for every new action/frame payload and regressions
for host-error constructor mapping, frame liveness, typed short-circuiting,
handler/error mapping, fallback, bracket/finally behavior, cleanup precedence,
and unhandled-error reporting.

Migrated every executable fixture and example from the P2 `IO () a` bridge to
`Task`, refreshed the P3-authorized CST/type/editor expectations, and updated
README.md, docs/prelude.md, docs/tutorial.md, and docs/vm.md. Existing run
outputs remain byte-identical; the only new outputs belong to the two P3 run
goldens (`io_typed_errors` and `io_unhandled_error`).

Suites: run=pass (`cargo test --workspace`, including all run goldens)
diag=pass (`cargo test --workspace`, diagnostics goldens) unit=pass
(`cargo test --workspace`, including 31 `solveig-vm` tests) fmt+clippy=pass
(`cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`)
core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, all 31 VM tests)
cst-roundtrip=pass (`cargo test --workspace`). Additional focused gates/audits:
`cargo build --workspace`=pass; `cargo test --test golden_runner`=pass;
`git diff --check`=pass; no `*.snap.new` files remain; no stale unary IO entry
signature remains outside the historical plan; each new production function
has one definition.

Guide audit: clean; no duplicate IO machine, continuation stack, allocation
path, stored type, unsafe code, lint suppression, global mutable state, panic
path, or out-of-scope cleanup was added. Architecture: owning crates =
`solveig-ast`, `solveig-driver`, and `solveig-vm`; one-sentence responsibilities
served = AST tables own builtin identities and constructor roles, the driver
owns compiler primitive schemes and the source Prelude, and the VM owns inert
IO execution, runtime values, scheduling boundaries, and GC tracing. Type
registry: updated the existing `IoAction` and `Continuation` rows; no new Rust
struct or enum was introduced. Libraries added: none; the work is
Solveig-specific type/runtime machinery and reuses the existing tables, heap,
continuation stack, worker protocol, and collector.

Deviations/discoveries: DECISIONS.md #89 records that P3 fully guarantees
cleanup for success and typed failure, while P4 extends the same retained frame
through defect unwinding and J2 closes interruption races with masking. It also
records why contextually infallible primitives quantify their error slot rather
than returning an otherwise-unwidenable `IO Never` action.
Next: P4 introduce the VM defect representation for explicit `error`, division
by zero, and exhaustion; unwind defects through the existing continuation
stack and cleanup frames; add `catchDefect` scope boundaries; keep spawned
defects thread-local; and prove that `bracket` releases on a defect.

### 2026-08-11 — P4 DONE
Did: Added the closed Prelude `Defect` ADT with `Error String`,
`DivisionByZero`, `StackExhausted`, and `HeapExhausted`, plus polymorphic
`error` and `catchDefect`. Division and modulo by zero now enter the defect
channel, while traps, cycles, scheduler failures, and other VM infrastructure
errors remain uncatchable `RuntimeError`s.

Extended the existing IO continuation machine with defect-handler and
defect-restoration frames. A defect skips ordinary calls, binds, and typed-error
handlers; publishes the same failure to global waiters; runs retained
`finally`/`bracket` cleanup; and enters the nearest `catchDefect` handler.
Cleanup defects replace the saved defect, and uncaught spawned defects remain
local to and are reported by the child process. Added collector tracing for all
new action/frame payloads and rooted handlers, cleanup actions, and materialized
defect values across recovery collection.

Added deterministic managed stack and live-heap-object ceilings, configurable
for regression tests with `SOLVEIG_STACK_LIMIT` and `SOLVEIG_HEAP_LIMIT`.
Heap exhaustion first performs a full collection and reports a defect only if
the retained live set remains at the ceiling. Added end-to-end coverage for all
four defect constructors, typed-error/defect separation, nested cleanup
precedence, bracket release, thread locality, stable uncaught rendering, and
catchable stack and heap exhaustion. Updated the Prelude and VM contracts and
the public API/type goldens.

Suites: run=pass (`cargo test --workspace`, including all run goldens and 15
project-capture regressions) diag=pass (workspace diagnostics goldens)
unit=pass (`cargo test --workspace`, including 31 `solveig-vm` tests)
fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, all 31 VM tests)
cst-roundtrip=pass (`cargo test --workspace`). Additional focused gates:
`cargo build --workspace`=pass; `cargo test --test golden_runner --quiet`=pass;
`cargo test --test run_project_capture --quiet`=pass; `git diff --check`=pass;
no `*.snap.new` files remain. Existing run output is unchanged except for the
P4-authorized uncaught division-by-zero wording in the two spawn failure
fixtures; the two new defect fixtures have their specified output.

Guide audit: clean; one `DefectKind`, one defect-unwind path, one managed
resource check, and the existing continuation/collector machinery are reused.
No unsafe code, lint suppression, global mutable state, panic path, duplicate
runtime machine, or out-of-scope cleanup was added. Architecture: owning crates
= `solveig-ast`, `solveig-driver`, and `solveig-vm`; one-sentence
responsibilities served = AST tables own builtin and constructor identities,
the driver owns source declarations and primitive schemes, and the VM owns
defect tagging, unwind order, resource ceilings, scheduling boundaries, and GC
tracing. `solveig-resolve` changes only the existing builtin documentation
table. Type registry: added `DefectKind` and updated the existing
`RuntimeError`, `IoAction`, and `Continuation` rows. Libraries added: none;
this is Solveig-specific language and runtime machinery built on the existing
heap, continuation stack, scheduler, and compiler tables.

Deviations/discoveries: DECISIONS.md #90 records the closed source
representation, the private runtime tag, strict-evaluation scope boundary, and
managed exhaustion policy. The existing million-bind regression required the
default combined stack/continuation ceiling to remain above four million; test
overrides still make exhaustion deterministic without reducing valid program
headroom.
Next: P5 write `docs/errors.md` as the canonical guide to the three distinct
failure channels (typed `IOError`, catchable `Defect`, and uncatchable VM
infrastructure errors), include recovery and cleanup examples, link it from the
adjacent public docs, and run the Phase P exit audit.

### 2026-08-12 — P5 DONE — PHASE P COMPLETE
Did: Added `docs/errors.md` as the canonical guide to Solveig's three language
failure channels: typed errors, defects, and interruption. It explains when a
failure belongs in `IO e a`, why `catchError` and `catchDefect` cannot catch
each other's channel, strict evaluation's scope-installation boundary, spawned
defect isolation, cleanup ordering and replacement semantics, and why VM
infrastructure failures remain outside program recovery. It also makes the J2
boundary explicit: interruption and masking are specified here but their
public operations and implementation remain owned by J2 under decision #89.

Added worked typed-error, defect-recovery, and bracket-on-defect examples. Each
complete example was compiled and run against the repository binary; the
cleanup example produced `use resource`, `release resource`, then `division by
zero`, proving release precedes the defect handler. Documented that incomplete
matches are compile-time `TC0016` errors and that empty `Never` matches are
vacuously exhaustive. Linked the guide from README.md, docs/prelude.md,
docs/tutorial.md, and docs/diagnostics.md.

Phase P exit audit: `IO e a`, `Task`, `Never`, the closed `IOError` and
`Defect` ADTs, typed-error combinators, cleanup scopes, and defect scopes are
present throughout the public Prelude; every example and golden uses the
binary IO representation; typed-error and defect behavior has end-to-end and
VM coverage; and the three-channel contract is now canonical documentation.
Interruption implementation/tests are intentionally not claimed by Phase P:
decision #89 assigns the masking and delivery guarantee to J2.

Suites: run=pass (`cargo test --workspace`, including all run goldens and 15
project-capture regressions; existing output byte-identical) diag=pass
(`cargo test --workspace`, all diagnostic goldens) unit=pass
(`cargo test --workspace`, including 31 `solveig-vm` tests)
fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, all 31 VM tests)
cst-roundtrip=pass (`cargo test --workspace`). Additional audits:
`cargo build --workspace`=pass; `git diff --check`=pass; no golden, snapshot,
Cargo manifest, or lockfile changed; no `*.snap.new` files remain.

Guide audit: clean; the tracked task diff is documentation-only and adds no
algorithm, function, module, stored type, suppression, unsafe code, mutable
state, or out-of-scope cleanup. Architecture: owning artifact = repository
public documentation; one-sentence responsibility served = it records the
cross-layer language contract already owned by the checker, Prelude, and VM
without moving implementation responsibility between crates. Type registry:
unchanged; P5 adds, removes, and unifies no compiler or VM type. Libraries
added: none.

Owner-reported Prelude observation: top-level `prelude.list` definitions are
already exported generically and ordinary modules implicitly import the whole
API. The source is currently embedded into `solveig-driver` with `include_str!`,
so a new `zip` or `take` is invisible to an already-built/running CLI or LSP
until that binary is rebuilt and the language server restarted. No export
whitelist or compiler defect was found; S2 is the planned change from embedded
sources to Prelude files shipped beside the binary.

Deviations/discoveries: none requiring a new decision. The interruption
boundary follows existing decision #89, and the embedded Prelude behavior
follows locked decision 35 plus the planned S2 migration.
Next: J1 add typed channels as the first mutable VM heap object, including the
write barrier, GC tracing, blocking send/receive semantics, deterministic
scheduler tests, public Prelude signatures over the final `IO e a` model, and
the required runtime GC-stress gate.

### 2026-08-12 — Owner-approved pre-J1 follow-up DONE
Did: Fixed hover for resolved type-alias references such as `Task` by retaining
the existing typed module API aliases in `solveig-ide`'s derived compilation
artifacts and rendering them through the existing source-signature printer.
The LSP remains a protocol-only adapter and now exposes the resulting alias
signature, documentation, provenance, and exact source range as highlighted
Solveig Markdown. Added protocol-agnostic IDE and LSP-boundary regressions for
`Task ()`.

With owner approval, refreshed the two type API goldens left stale by the
previous `prelude.list` addition. The reviewed diff contains only the intended
public schemes for `drop`, `dropWhile`, `take`, `takeWhile`, `zip`, and
`zipWith`, in both the human-readable expectations and their Insta snapshots;
no `*.snap.new` files remain.

Suites: run=pass (`cargo test --workspace`, including all run goldens)
diag=pass (`cargo test --workspace`, all diagnostic goldens) unit=pass
(`cargo test --workspace`, including the new IDE and LSP hover regressions)
fmt+clippy=pass (`cargo fmt --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) cst-roundtrip=pass (`cargo test --workspace`).
Additional gates: `cargo build --workspace`=pass;
`UPDATE_GOLDEN=1 INSTA_UPDATE=always cargo test --test checker_type_golden`=pass;
the golden diff was manually limited to the six approved Prelude schemes.
GC stress=n/a (the task changes only retained IDE metadata, rendering, tests,
and type snapshots; it does not touch the VM, lowering, or heap allocation).

Guide audit: clean; alias data continues to have one compiler-owned
`TypeAlias` representation, and the IDE retains only the source name required
for display alongside that representation. No duplicate parser, resolver,
signature printer, stored language type, unsafe code, lint suppression, panic
path, global mutable state, or out-of-scope cleanup was added. Architecture:
owning crate = `solveig-ide`, whose responsibility is protocol-agnostic editor
features derived from driver snapshots; `solveig-lsp` only verifies protocol
conversion. Type registry: updated the existing `CompilationArtifacts` row;
no new struct or enum was introduced. Libraries added: none.

Deviations/discoveries: Prelude source is embedded at build time, so editor
users must rebuild and restart the language server after changing it. Every
new top-level Prelude value is currently part of the public API and therefore
intentionally changes the checker type goldens; implementation-only changes
whose exported schemes stay identical do not.
Next: J1 add typed channels as the first mutable VM heap object, including the
write barrier, GC tracing, blocking send/receive semantics, deterministic
scheduler tests, public Prelude signatures over the final `IO e a` model, and
the required runtime GC-stress gate.

### 2026-08-12 — J1 DONE
Did: Added the primitive `Chan a` type and the six public channel operations:
context-polymorphic unbounded and bounded construction, blocking `send` and
`recv`, non-blocking `tryRecv`, and idempotent `closeChan`. Added
`ChannelClosed` to the closed `IOError` ADT. Bounded channels park senders when
full, all waiter queues are scheduler-owned FIFO queues, direct sender/receiver
handoff preserves deterministic ordering, closing retains queued values, and
closed operations resume through the typed-error path. Invalid bounded
capacities raise a catchable `Error` defect when the construction action runs.

Implemented `Chan` as the VM's first mutable managed-heap object. Its queued
values live in a traced side payload; old-channel/nursery-value mutation passes
through the channel write barrier and remembered set. Minor and major GC now
trace channel objects, IO actions, blocked channel identities, pending wake
results, waiter-map keys, and parked sender values. Added focused regressions
that repeatedly collect queued nursery strings and collect a value held only by
a parked sender.

Added deterministic end-to-end goldens for ping-pong, bounded backpressure,
open-empty `tryRecv`, queue-preserving close and all closed-operation errors,
receiver and sender close wakeups, FIFO senders and receivers, 100 producers,
and invalid capacity recovery. Updated the Prelude, error, VM, and README docs,
the builtin API/type snapshots, the phase contract, decision #91, and the type
registry. No package or dependency was added.

Suites: run=pass (`cargo test --workspace`, including all channel run goldens)
diag=pass (`cargo test --workspace`, all diagnostic goldens) unit=pass
(`cargo test --workspace`, including 33 `solveig-vm` tests) fmt+clippy=pass
(`cargo fmt --all -- --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm --quiet`, 33/33 VM tests)
cst-roundtrip=pass (`cargo test --workspace`). Additional gates:
`cargo build --workspace`=pass; `git diff --check`=pass; checker type snapshots
were deliberately refreshed after reviewing the twelve new channel schemes;
no `*.snap.new` files remain.

Guide audit: clean. Channel mutation has one heap API and one remembered-set
insertion path; blocking and waking have one scheduler-owned implementation;
all new IO primitives remain inert values until interpreted. No duplicate
representation, unsafe code, lint suppression, global mutable state, unrelated
cleanup, or dependency was added. Architecture: `solveig-ast` owns primitive
identities/types, `solveig-driver` owns source/API schemes, and `solveig-vm`
owns heap objects, scheduling, execution, and collection. Type registry: added
or updated `Chan`, `ChanId`, `ChannelWaiters`, `ChannelResult`,
`ChannelOutcome`, `HeapObject`, `IoAction`, `Process`, `BlockReason`, and
`Runtime`. Libraries added: none.

Deviations/discoveries: decision #91 resolves the stale `IO Never` constructor
signatures in the J1 text using decision #89's contextual-error rule, and locks
closed-empty `tryRecv`, idempotent close, and invalid-capacity behavior. The
phase text was corrected before implementation. No J2 interruption machinery
was pulled forward.
Next: J2 structured interruption and cleanup. Read the required PLDI 2001
reference first, then add `killThread`, masking/delivery state, cancellation of
blocked channel and worker-IO waits, and the `bracket` cleanup guarantees and
goldens without changing J1's FIFO channel contract.

### 2026-08-12 — J2 DONE
Did: Added `killThread : ThreadId -> Task ()` and scoped, nested
`mask : IO e a -> IO e a`, backed by inert primitive IO actions and one pending
`Interruption` flag plus mask-depth counter per process. Runnable delivery uses
the existing scheduler/safe-point cadence; channel and worker operations that
actually park remain interruptible while masked. Killing unknown or stopped
threads succeeds, and non-main interruption retires silently rather than
entering either the typed-error or defect channel.

Interruption now unwinds the existing continuation stack, skips typed and
defect handlers, restores claimed global thunks and wakes their waiters, and
runs every installed cleanup masked. `finally` restores the caller's mask state
for its action, while `bracket` masks acquisition/installation and release but
restores the prior state for use. Cleanup failure retains the established
replacement rule. Blocked channel registrations are removed before wakeup;
blocked worker registrations become cancellation tombstones whose eventual
host completion can only free the request slot and is not treated as
scheduler-progress-capable work.

Added deterministic run goldens for a pure spinner, a channel waiter, bracket
release, deferred masked delivery, nested masks, and an interruptible masked
receive. Added focused VM regressions for worker-request cancellation, nested
mask restoration, and interrupted global-owner recovery. Updated the Prelude,
README, error and VM docs, builtin API/type snapshots, type registry, and
decision #92. No test uses a real sleep; timer cancellation and the requested
blocked-`sleep` case remain with J3, which owns the first timer operation.

Suites: run=pass (`cargo test --workspace`, including all six J2 goldens)
diag=pass (`cargo test --workspace`, all diagnostic goldens) unit=pass
(`cargo test --workspace`, including 36 `solveig-vm` tests) fmt+clippy=pass
(`cargo fmt --all -- --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 36/36 VM tests)
cst-roundtrip=pass (`cargo test --workspace`). Additional gates:
`cargo build --workspace`=pass; `git diff --check`=pass; checker type snapshots
were deliberately refreshed and manually limited to the five new public and
private interruption schemes in each generated/text pair; no `*.snap.new`
files remain.

Guide audit: clean. Interruption delivery and unwind each have one VM-owned
implementation, reuse the existing continuation stack and scheduler cadence,
and introduce no handler stack, polling loop, unsafe code, lint suppression,
panic path, global mutable state, or unrelated cleanup. Exact new-function
searches found one definition each. Architecture: `solveig-ast` owns builtin
identities, `solveig-driver` owns source/API schemes and Prelude composition,
and `solveig-vm` owns process state, cancellation, scheduling, worker ownership,
and execution. Type registry: updated `IoAction`, `Continuation`, `Process`, and
`ProcStatus`; added `Interruption` and internal `RequestOwner`. Libraries added:
none.

Deviations/discoveries: decision #92 records the public mask shape, asynchronous
no-op treatment of dead/unknown targets, worker tombstones, the deliberate lack
of `uninterruptibleMask`, and the J3 timer boundary. The implementation follows
the PLDI 2001 interruptible-operation rule: runnable cleanup is masked, but a
later kill can still stop cleanup if it blocks indefinitely.
Next: J3 timers and virtual time. Add `sleep`, a scheduler-owned timer queue and
typed timer block reason, deterministic logical-clock advancement with no real
sleeps, and connect timer cancellation to J2's interruption path. Decide and
record whether the scheduler's combined timer/worker wait requires the already
approved `crossbeam-channel` dependency before adding any package.

### 2026-08-12 — J3 DONE
Did: Added `sleep : Int -> Task ()` as an inert IO primitive. Positive sleeps
register the current process in a scheduler-owned ordered `TimerQueue` and park
with `Blocked(Timer(Deadline))`; non-positive sleeps complete immediately.
Normal execution derives runtime-local monotonic deadlines from `Instant`.
Captured execution and `SOLVEIG_SCHED_DETERMINISTIC=1` use logical milliseconds
and jump to the earliest deadline only when the FIFO run queue is empty.
Simultaneous deadlines wake in process-identity order.

Integrated timers with the existing worker scheduler without polling:
`std::sync::mpsc::Receiver::recv_timeout` waits for either an IO completion or
the earliest real deadline, while a timer-only scheduler waits directly until
that deadline. No package was added. J2 interruption now removes the exact
timer registration and wakes the sleeper to unwind, including masked sleeps.

Added deterministic run goldens for deadline ordering, zero/negative immediate
completion, and killing a thread blocked in a masked sleep with cleanup. Added
focused VM regressions for virtual deadline ordering, exact cancellation, and
simultaneous-deadline ordering. Updated Prelude/API schemes and snapshots,
README, Prelude and VM docs, type registry, and decision #93.

Suites: run=pass (`cargo test --workspace`, including all three J3 goldens)
diag=pass (`cargo test --workspace`, all diagnostic goldens) unit=pass
(`cargo test --workspace`, including 39 `solveig-vm` tests) fmt+clippy=pass
(`cargo fmt --all -- --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 39/39 VM tests)
cst-roundtrip=pass (`cargo test --workspace`). Additional gates:
`cargo build --workspace`=pass; `git diff --check`=pass; checker type snapshots
were deliberately refreshed and manually limited to the public and primitive
`sleep` schemes; no `*.snap.new` files remain; `Cargo.toml` and `Cargo.lock`
are unchanged.

Guide audit: clean. One VM-owned timer module holds the timer identity, clock,
and queue; `scheduler::next_runnable` remains the single selection loop, and
the existing process/block/outcome machinery is reused. No duplicate timer
algorithm, second scheduler, unsafe code, lint suppression, panic on user
input, global mutable state, real-time test synchronization, or unrelated
cleanup was added. The two `cancel` methods operate on distinct scheduler
registries (`IoSubsystem` requests versus `TimerQueue` entries), not duplicate
algorithms. Architecture: `solveig-ast` owns the builtin identity,
`solveig-driver` owns its source/API scheme, and `solveig-vm` owns timers,
blocking, waking, cancellation, and execution. Type registry: updated
`IoAction`, `Process`, `BlockReason`, and `Runtime`; added `Deadline`,
`TimerEntry`, `TimerClock`, and `TimerQueue`. Libraries added: none.

Deviations/discoveries: decision #93 records why `crossbeam-channel` is not
needed, which execution paths use virtual time, the non-positive duration rule,
and deterministic simultaneous-deadline ordering. The standard receiver's
timeout operation expresses J3's two-way real-time wait directly.
Next: J4 structured concurrency combinators entirely in Prelude source:
`withThread`, `race`, `concurrently`, and `timeout`, composed from `bracket`,
`killThread`, typed channels, and `sleep`. Add no runtime primitive; if the
locked set cannot express a combinator correctly, stop and report.

### 2026-08-12 — J4 BLOCKED
Did: Audited all four locked J4 signatures against the J1–J3 primitives and
the three-channel error model before editing implementation code. Typed child
failures are expressible in Prelude: `catchError` can turn `IO e a` into a
channel value and the parent can propagate the recovered `e` with `failIO`.
Asynchronous `killThread` can also satisfy the no-outliving rule at library
level by having each child signal a private completion channel from `finally`
and making scope cleanup wait for that acknowledgement.

The defect path is not expressible. A worker can use `catchDefect` to send the
exact `Defect` value to its parent, but Prelude has no operation that raises an
existing `Defect` value. `error` can reproduce only `Error String`; it cannot
faithfully re-raise `DivisionByZero`, `StackExhausted`, or `HeapExhausted`.
Ignoring the path would let a child defect leave `race` or `concurrently`
blocked, while converting it to a new `Error` would violate the locked
three-channel and child-failure-propagation semantics. Decision #94 records
the required owner choice. No combinator or runtime implementation was added.

Suites: build=pass (`cargo build --workspace`) test=pass
(`cargo test --workspace`) fmt=pass (`cargo fmt --all -- --check`)
clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`)
gc-stress=n/a (the blocked audit changed planning documents only).

Guide audit: clean. No code, type, dependency, syntax, runtime primitive, or
public API was added. Architecture and type registry are unchanged. Libraries
added: none.

Next: Resolve decision #94. Recommended: approve one private
`prelude.prim.raiseDefectIO : forall e a. Defect -> IO e a` primitive that
resumes the existing defect-unwind channel from a captured value, then return
J4 to `[~]` and implement the four combinators and deterministic goldens.

### 2026-08-12 — J4 DONE
Did: With owner approval of decision #94, added the private
`prelude.prim.raiseDefectIO : forall e a. Defect -> IO e a` operation as one
inert `RaiseDefect` IO action. Execution resumes the existing heap-value defect
unwind path; it adds no public Prelude wrapper and no second exception stack.
The action's defect value is traced by minor and major collection, with a
focused relocation regression. Spawned children now inherit the parent's mask
depth, following the PLDI 2001 fork-masking rule, so library code can install
cleanup before explicitly restoring the child action's interruption state.

Added `withThread`, `race`, `concurrently`, and `timeout` entirely in Solveig
Prelude source over `bracket`, `spawn`, `killThread`, channels, and `sleep`.
`withThread` uses a private two-consumer installation handshake plus a finished
acknowledgement, so asynchronous cancellation cannot leave scope cleanup
waiting for a child that never installed its cleanup. Release interrupts the
child and waits for its unwind before returning. Race losers and timed-out work
are therefore gone before their combinators return. Worker outcomes preserve
typed errors and all four exact defect constructors.

Added deterministic run goldens for normal and interrupted `withThread`
cleanup; race success, loser cancellation, and typed failure; concurrent
success and custom typed failure; virtual-time timeout; and exact propagation
of `Error`, `DivisionByZero`, `StackExhausted`, and `HeapExhausted`. Updated
Prelude/API schemes and snapshots, hover docs, README, Prelude/error/VM docs,
type registry, and decision #94's resolution.

Suites: run=pass (`cargo test --workspace`, including all five J4 goldens)
diag=pass (`cargo test --workspace`, all diagnostic goldens) unit=pass
(`cargo test --workspace`, including 40 `solveig-vm` tests) fmt+clippy=pass
(`cargo fmt --all -- --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 40/40 VM tests)
cst-roundtrip=pass (`cargo test --workspace`). Additional gates:
`cargo build --workspace`=pass; `git diff --check`=pass; checker type snapshots
were deliberately refreshed and manually limited to the four public J4 schemes
plus the private primitive; no `*.snap.new` files remain; `Cargo.toml` and
`Cargo.lock` are unchanged.

Guide audit: clean. The only new runtime behavior is one inert action entering
the pre-existing defect unwind and inherited mask initialization at process
creation. No handler stack, scheduler, channel algorithm, timer algorithm,
unsafe code, lint suppression, panic path, global mutable state, public helper,
or unrelated cleanup was added. Exact new-function searches found one
definition each. Architecture: `solveig-ast` owns primitive identity,
`solveig-driver` owns primitive schemes and Prelude composition,
`solveig-resolve` owns public hover summaries, and `solveig-vm` owns inert
actions, mask inheritance, GC tracing, and execution. Type registry updated
for `IoAction` and `Process`. Libraries added: none.

Deviations/discoveries: decision #94 is resolved in favor of the minimal
private primitive. J4 also makes the existing `killThread` asynchrony visible:
structured cleanup must wait for child completion rather than equating a sent
interruption request with termination. Inherited spawn masking closes the
installation race without changing the public `spawn` signature.
Next: J5 non-blocking TCP sockets. Measure the many-blocked-socket acceptance
shape first and raise the event-loop dependency question before coding if the
existing worker pool cannot support it.

### 2026-08-12 — J5 BLOCKED
Did: Measured the existing Phase I offload topology before writing socket code.
`IoSubsystem` has exactly four fixed workers, and each request occupies its
assigned worker until the blocking host operation returns. A J5 many-client
case set at 16 simultaneous socket waiters therefore exceeds the pool by 4x;
more importantly, the in-program echo acceptance shape can consume one waiter
for `accept` plus one server-side `recvBytes` and one client-side `recvBytes`
per active connection, so even two active connections require five waiters.
Once four socket calls block, the operation that would make one of them ready
can remain queued behind them. Increasing the constant only moves this
deadlock boundary and does not meet the locked many-process requirement.

The pre-code API audit found a second ordering conflict: J5 requires
`sendBytes` and `recvBytes`, but the compiler-known immutable `Bytes` type is
owned by the later L2 task in both PHASE_L_IO_DEPTH.md and TYPE_REGISTRY.md,
and no `Bytes` type exists in the implementation today. Decision #95 records
both owner choices. No socket code, dependency, or public API was added.

Suites: build=pass (`cargo build --workspace`) test=pass
(`cargo test --workspace`) fmt=pass (`cargo fmt --all -- --check`)
clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`)
gc-stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`).

Guide audit: clean. This was the dependency and task-boundary checkpoint
mandated by J5; no implementation files, algorithms, types, unsafe code,
lint suppressions, or dependencies changed. Architecture and type registry are
unchanged. Libraries added: none.

Next: Resolve decision #95. Recommended: approve `mio` for a single
readiness-driven socket subsystem owned by `solveig-vm`, and move the minimal
compiler-known immutable `Bytes` value/conversions from L2 into J5 while
leaving handle/file byte operations in L2. Then return J5 to `[~]` and
implement the TCP API and its hermetic acceptance tests.

### 2026-08-12 — J5 DONE
Did: Added compiler-known immutable `Bytes` and `Socket` types, the pure byte
conversion/inspection surface, and the complete TCP `Task` API. `Bytes` uses
the existing heap byte arena and participates in nursery promotion, old-object
reclamation, display, and all GC/debug tracing. Invalid UTF-8 is represented as
`Err (InvalidUtf8 message)` rather than a VM defect. The public Prelude now
contains the two-parameter `data Result e a = Ok a | Err e`, the six socket
error constructors, documented wrappers, and
the exact J5 schemes.

Implemented one `mio` readiness thread that owns all listeners, streams,
pending operations, and a monotonic `SocketId` side table. It feeds the
existing `IoSubsystem` completion channel and request table, so socket waits
use the same scheduler block/wakeup path without consuming the four blocking
IO workers or introducing a second scheduler. Interest registration exists
only while an operation is pending; accepts, reads, and partial writes retain
FIFO order. Cancellation removes the exact operation, cancellation of an
unreturned connect closes that stream, explicit close fails pending operations,
and never-reused ids prevent stale socket values from aliasing later resources.
Listeners bind IPv4 loopback; `connect` accepts IP literals and `localhost`,
with DNS intentionally out of scope. `listen 0` returns the OS-assigned port in
`Pair Socket Int` as recorded by decision #96.

Added deterministic goldens for byte operations, one-program TCP echo on an
OS-assigned port, refused connection as `ConnectError`, cancellation of a
blocked `accept`, and 16 concurrent clients (four times the old worker ceiling).
Updated exhaustive `IOError` fixtures, checker snapshots, public hover docs,
README, Prelude/error/VM docs, Phase L's narrowed byte scope, the type registry,
library inventory, and decisions #95/#96. Split the socket code by ownership:
the 582-line event-loop coordinator and 321-line per-resource state module both
remain below the code-guide file limit.

Suites: run=pass (`cargo test --workspace`, including all five J5 goldens)
diag=pass (`cargo test --workspace`, all diagnostic goldens) unit=pass
(`cargo test --workspace`, including 41 `solveig-vm` tests) fmt+clippy=pass
(`cargo fmt --all -- --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 41/41 VM tests)
cst-roundtrip=pass (`cargo test --workspace`). Additional gates:
`cargo build --workspace`=pass; `cargo test -p solveig-vm`=pass;
`git diff --check`=pass; all checker snapshots were deliberately refreshed and
limited to the new J5 public/private schemes; no `*.snap.new` files remain.

Guide audit: clean. No unsafe code, lint suppression, panic path, global
mutable state, descriptor-in-heap representation, per-socket OS thread, async
runtime, or unrelated cleanup was added. Architecture: `solveig-ast` owns
compiler-known identities, `solveig-driver` owns schemes and Prelude
composition, `solveig-resolve` owns public hover summaries, and `solveig-vm`
owns byte storage, opaque socket values, readiness resources, cancellation,
and typed completion conversion. Type registry updated. Library added: `mio`
1.2.2 with only `net` and `os-poll`, owner-approved in decision #95.

Deviations/discoveries: the historical `listen : Int -> Task Socket` shape
could not support the required port-zero in-program client; decision #96
changes it to `Task (Pair Socket Int)`. The four-worker Phase I path is retained
for terminal and file operations but is deliberately bypassed for readiness
socket operations after the measured deadlock boundary from the preceding J5
checkpoint.

Next: J6 concurrent downloader acceptance program. Resolve its required TLS
choice first; recommend decision option 1, plain HTTP against an in-process
loopback test server, so the golden stays hermetic while exercising sockets,
bounded channels, worker concurrency, progress reporting, and `catchError`.

### 2026-08-12 — J6 DONE
Did: Recorded owner-approved decision #97 and added
`examples/concurrent_downloader`, a self-contained HTTP/1.0 acceptance program.
It binds an OS-assigned loopback port, runs its server in a structured child,
and downloads four resources through two workers fed by a capacity-two job
channel. The client accumulates fragmented TCP reads, finds the HTTP header
terminator in `Bytes`, checks the status, extracts response bodies, aggregates
18 successful payload bytes, reports deterministic completion counts, and
recovers one deliberate 404 through `catchError` as a typed `IOError`. Every
connection and the listener use bracketed/final cleanup. No internet service,
real-time delay, external process, TLS, redirect, or chunked encoding is used.

The golden runner executes the source under `examples/concurrent_downloader`
directly rather than maintaining a copied fixture. Added its byte-identical
text/insta snapshots, an example README describing its scope, and root README
run/discovery entries.

The integrated downloader GC-stress run exposed a J5 allocation bug that the
package stress suite's earlier shape did not reach: `bytesToString` allocated
its decoded `String` and `Ok` wrapper without rooting the intermediate value or
safe-pointing between allocations. The invalid-UTF-8 branch had the same latent
problem across its message, `InvalidUtf8`, and `Err` allocations. Both paths
now pre-validate constructor tags, retain intermediate values in the process's
temporary roots, and safe-point between heap objects. Added one-slot-nursery
regressions for both valid and invalid UTF-8 results; the full downloader now
passes with `SOLVEIG_GC_STRESS=1`.

Suites: run=pass (`cargo test --workspace`, including the directly executed J6
example golden) diag=pass (`cargo test --workspace`, all diagnostic goldens)
unit=pass (`cargo test --workspace`, including 42 `solveig-vm` tests)
fmt+clippy=pass (`cargo fmt --all -- --check`;
`cargo clippy --workspace --all-targets -- -D warnings`) core-lint=pass
(`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 42/42 VM tests;
`SOLVEIG_GC_STRESS=1 cargo run -- --project-root
examples/concurrent_downloader`, exact golden output) cst-roundtrip=pass
(`cargo test --workspace`). Additional gates: `cargo build --workspace`=pass;
focused `bytesToString` tests=pass; `git diff --check`=pass; no `*.snap.new`
files remain.

Guide audit: clean. No unsafe code, lint suppression, panic path, global
mutable state, public primitive, dependency, production HTTP abstraction, or
unrelated cleanup was added. Architecture and type registry are unchanged; the
only runtime correction follows the existing temporary-root/safe-point model.
The touched builtin implementation had grown past the guide limit during J5,
so it is now split by ownership into a 691-line registry/numeric/IO module, a
338-line text/bytes module, and a 40-line network-constructor module. Libraries
added: none.

Deviations/discoveries: the Solveig lexer intentionally has no `\r` escape, so
the example spells HTTP carriage returns as `\u{d}`. The J6 stress acceptance
was stronger than the mandatory package-scoped gate and found the rooted
multi-allocation defect described above; it was fixed in scope because J6
cannot be accepted if its program violates the collector invariant.

Next: J7 `docs/concurrency.md`. Document the complete green-thread/channel/
interruption/timer/structured-concurrency/socket model, distinguish runtime
primitives from Prelude combinators, state fairness and determinism guarantees,
and explain how concurrent Solveig code is tested. Then run the Phase J exit
criteria and close the phase.

### 2026-08-13 — J6 REAL-NETWORK FOLLOW-UP DONE
Did: Revised the user-facing concurrent downloader so its default mode resolves
`neverssl.com` and schedules four real HTTP/1.0 requests through the existing
two-worker bounded-channel pool. Added public `resolveHost : String -> Task
String` and dedicated `ResolveHostError String`. Host names become owned Rust
text at an allocation safe point, resolve to one IPv4 address on the existing
blocking IO pool, and only then enter the readiness socket subsystem; neither
the VM scheduler nor the single socket event loop performs blocking DNS. No
package or async runtime was added.

Retained the original in-program HTTP server behind `--local`; the example's
new `args.txt` makes the golden suite select that deterministic, offline path.
Successful response bodies are written concurrently to four fixed
`downloads/download-N.txt` paths. The directory-local `.gitignore` retains only
itself, `writeFile` replaces each path on every attempt, each full response is
capped at one megabyte, and a five-second real-time structured timeout prevents
an unavailable public endpoint from blocking the demo indefinitely. Two
successive real-mode runs retained exactly four ignored output files. This
environment allowed DNS but timed out plain-HTTP response traffic, so both runs
completed with four handled failures; the local acceptance path completed with
the unchanged three-success/one-failure, 18-byte summary.

Updated Prelude/error/VM documentation, hover summaries, the root and example
READMEs, the Phase J surface, type registry, decision #98, exhaustive `IOError`
fixtures, and the intentional checker/run snapshots.

Suites: run=pass (`cargo test --workspace`, including the directly executed
downloader in `--local` mode) diag=pass (`cargo test --workspace`) unit=pass
(`cargo test --workspace`, 42 VM tests) fmt+clippy=pass (`cargo fmt --all --
--check`; `cargo clippy --workspace --all-targets -- -D warnings`)
core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 42/42;
`SOLVEIG_GC_STRESS=1 cargo run -- --project-root
examples/concurrent_downloader -- --local`, exact golden output)
cst-roundtrip=pass (`cargo test --workspace`). Additional gates: `cargo build
--workspace`=pass; two checker snapshots and the downloader run snapshot were
deliberately refreshed/verified, with the downloader output remaining
byte-identical; no `*.snap.new` files remain.

Guide audit: clean. The touched compiler builtin scheme module remains below
700 lines. DNS uses the standard library on the existing typed worker request
boundary; heap actions retain only VM values, host workers receive no VM
references, and typed errors are constructed only after scheduler wakeup.
Libraries added: none.

Next: J7 `docs/concurrency.md`, followed by the Phase J exit audit. Document the
now-complete scheduler, channel, interruption, timer, structured-concurrency,
DNS, and readiness-socket model; clearly distinguish primitives from Prelude
combinators and real execution from deterministic test mode.

### 2026-08-13 — J7 AND PHASE J DONE
Did: Added `docs/concurrency.md` as the canonical user/contributor guide to
Solveig concurrency. It documents the one-bytecode-thread green-thread model,
shared heap and per-process state, runtime-versus-Prelude boundary, FIFO typed
channels and bounded backpressure, interruption delivery and nested masking,
`finally`/`bracket`, the structured child-lifetime rule, timers and virtual
time, blocking IO workers, DNS, readiness-driven TCP resources, fairness and
determinism guarantees, deadlock reporting, and the exact testing strategy.
It explicitly distinguishes scheduler determinism from OS IO completion order
and explains why tests use channel gates and loopback rather than timing or the
internet. Added README and Prelude-guide links.

Phase J exit audit: channels, interruption/masking, timers, structured
combinators, basic DNS, and sockets all have deterministic coverage. The
channel old-to-young write barrier remains listed in `docs/vm.md`; both its
queued-value and parked-sender tests pass under stress. Repository tests use
virtual time rather than host sleeps, and network tests bind loopback port zero
rather than contacting the internet. The downloader remains documented and
golden-tested through its `--local` mode with exact output.

Suites: run=pass (`cargo test --workspace`, including all Phase J goldens and
the downloader acceptance program) diag=pass (`cargo test --workspace`)
unit=pass (`cargo test --workspace`, including 42 VM tests) fmt+clippy=pass
(`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D
warnings`) core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 42/42;
`SOLVEIG_GC_STRESS=1 cargo run -- --project-root
examples/concurrent_downloader -- --local`, exact golden output)
cst-roundtrip=pass (`cargo test --workspace`). Additional gate: `cargo build
--workspace`=pass; `git diff --check`=pass; no `*.snap.new` files remain.

Guide/architecture/registry/library audit: clean. J7 adds documentation only;
no Rust type, module, dependency, unsafe code, suppression, snapshot, or
observable program output changed. The guide describes existing ownership
without changing it: VM runtime owns scheduling/resources, Prelude Solveig
owns composable lifetime policy. Type registry unchanged. Libraries added:
none.

Next: Phase L, beginning with L1 handles and streaming. This is preferred over
reactivating the deferred Phase N REPL because the owner already chose to skip
N, while L directly compounds Phase J's proven offload, interruption, masking,
and bracket machinery and makes Solveig useful for general-purpose streaming
programs. L1 should begin with its Handle/IOMode/BufferMode representation and
lifetime design, then implement explicit close and `withFile` with typed
errors, deterministic goldens, and `docs/io.md` in the same task. Phase O
performance work remains later because its first task requires representative
IO/concurrency programs and baselines; Phase K is cancelled.

### 2026-08-13 — L1 DONE
Did: Added compiler-known abstract `Handle`, Prelude `IOMode` and `BufferMode`,
standard `stdin`/`stdout`/`stderr` handles, and the complete text-handle API:
`openFile`, `hClose`, `hFlush`, `hGetLine`, strict `hGetContents`, `hPutStr`,
`hPutStrLn`, `hIsEOF`, and `hSetBuffering`. `printLine`, `printStr`, and
`readLine` are now handle-based wrappers; `printStr` retains eager prompt
visibility and `readLine` retains its historical empty-string EOF result.
Added `withFile` through `bracket`, so close runs after success, typed failure,
defect, or interruption.

The VM keeps only opaque monotonic `HandleId` values. `IoSubsystem` routes them
through a side table to worker-owned host resources; each handle's operations
remain FIFO and newly opened files are distributed across the bounded blocking
pool. Host workers own the file, logical position, read-ahead, write buffer,
mode, and open/closed state and never receive a VM value or heap reference.
Terminal output defaults to line buffering; redirected output and files use an
8 KiB block default; positive custom block sizes, line buffering, and
unbuffered operation are supported. Every failure maps to its operation-specific
closed `IOError` constructor. GC tracing covers only operands retained by inert
actions and never owns or closes a host handle.

Added `docs/io.md` with ownership, strict UTF-8, buffering, error, performance,
and platform semantics; updated Prelude/error/VM docs and hover summaries.
Added a deterministic run golden covering all L1 primitives, all file and
buffer modes, line reads, strict read-back, EOF, every handle error category,
and `withFile` cleanup after typed failure and interruption. Existing exhaustive
`IOError` fixtures and the intentional checker API snapshots were updated.

Suites: run=pass (`cargo test --workspace`, including all run goldens and the
new handle acceptance program) diag=pass (`cargo test --workspace`) unit=pass
(`cargo test --workspace`, including 42 VM tests) fmt+clippy=pass (`cargo fmt
--all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`)
core-lint=pass (`cargo test --workspace`) gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 42/42; direct handle acceptance
program also passed under `SOLVEIG_GC_STRESS=1`) cst-roundtrip=pass (`cargo test
--workspace`). Additional gates: `cargo build --workspace`=pass; focused run
goldens=pass; checker type goldens=pass; `git diff --check`=pass; no
`*.snap.new` files remain.

Guide/architecture/registry/library audit: clean. VM runtime owns opaque handle
resources and blocking operations; compiler/resolve own the compiler-known type
and primitive schemes; Prelude owns composable lifetime policy. Split
compiler/VM builtin helpers and IO unwinding by concept; every touched
production module is below the 700-line hard limit. Type registry and decision
#99 updated. Libraries added: none.

Next: L2 byte-oriented handle and file operations: `readFileBytes`,
`writeFileBytes`, `hGetBytes`, and `hPutBytes`, with byte-for-byte round-trip and
invalid-UTF-8 coverage. The immutable `Bytes` core already exists from J5, so
L2 should reuse it rather than add another representation. After L2, continue
through L3 environment/filesystem/process, L4 time/randomness, and L5's
concurrent file capstone; then the owner's proposed package and standard-library
work naturally maps to Phase S.

### 2026-08-13 — L2 DONE
Did: Added `readFileBytes`, `writeFileBytes`, `hGetBytes`, and `hPutBytes` as
compiler-known primitives and documented Prelude functions. All four build
inert actions and use the existing bounded blocking-worker path; VM values are
resolved to owned Rust paths/byte vectors before offload, and returned vectors
become immutable heap `Bytes` only after scheduler wakeup. Whole-file byte IO
reuses `ReadFileError`/`WriteFileError`; handle byte IO reuses
`ReadHandleError`/`WriteHandleError`, preserving the operation-specific closed
error model without duplicate byte-only constructors.

`hGetBytes handle maximum` reads up to a non-negative count, returns a short
chunk at EOF (or when embedded stdin supplies one), and returns empty bytes at
EOF or for zero. Regular files fill the requested chunk unless EOF intervenes.
It shares L1's logical read position with text reads. `hPutBytes` shares L1's
write buffer with text output, including newline-byte line flushing and
byte-counted block buffering. No byte primitive performs UTF-8 decoding or
newline translation; explicit `bytesToString` remains the fallible decoding
boundary. Decision #100 records these semantics.

Added a deterministic run golden covering all four primitives, exact UTF-8
byte values, chunking, EOF, negative-count failure, mixed text/byte reads and
writes, and buffering. Added an integration test that starts with deliberately
invalid UTF-8 bytes and verifies whole-file and handle round-trips are
byte-identical while explicit decoding returns `InvalidUtf8`, with no panic or
replacement. Updated IO/Prelude/VM docs, hover summaries, intentional compiler
API snapshots, and the type registry.

Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=pass. Ran `cargo build --workspace`; `cargo test --workspace`;
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D
warnings`; `SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm` (42/42); and the L2
acceptance program directly under `SOLVEIG_GC_STRESS=1`. `git diff --check`
passes and no `*.snap.new` remains.

Guide/architecture/registry/library audit: clean. The VM owns handle/file host
resources and offload; the driver owns primitive schemes and Prelude source;
resolve owns editor-facing API documentation. Existing L1 regular-file logic
was split into `handle/file.rs`, and exhaustive IO-action tracing was split
into `vm/gc/io_action.rs`, leaving touched production modules below the
700-line hard limit. Existing registry rows were updated because no new
long-lived conceptual type was introduced. Libraries added: none.

Next: L3 environment, filesystem, and process operations. Start with the
environment and filesystem surface plus typed error vocabulary, then add
captured `runProcess` on the same blocking-worker boundary. This is the logical
next layer because L5's concurrent file capstone needs L3 file metadata and
directory operations, while L4 time/randomness is independent and can follow.

### 2026-08-13 — L3 ENVIRONMENT/FILESYSTEM SLICE DONE (L3 remains active)
Did: Added runtime-local `getEnv`, `setEnv`, sorted `getEnvironment`, and
`getProgName`, plus `getCurrentDirectory`, `setCurrentDirectory`,
`doesFileExist`, `doesDirectoryExist`, sorted `listDirectory`,
`createDirectory`, `removeFile`, `renameFile`, `getFileSize`, and
`getModificationTime`. Every primitive has a checked Prelude signature, inert
VM action, exact closed `IOError` constructor, GC tracing, hover documentation,
and public documentation. List-returning wrappers live above `prelude.list` in
`prelude.typeclasses`, matching the existing `getArgs` layering.

The runtime snapshots its UTF-8 host environment and canonical project-root
cwd. Mutations stay local to `IoSubsystem`; all relative file and handle paths
resolve against the logical cwd. Blocking metadata, directory, and mutation
operations cross the existing bounded worker pool as owned paths. Directory
results are sorted, file sizes use bytes, and modification times use signed
nanoseconds since the Unix epoch. Decision #101 records the open semantics.

Added a deterministic run golden covering environment round-trip, program
identity, cwd changes, file/directory existence, sorted listing, create/write/
size/time/rename/remove behavior, fixture-relative reads, and specific failure
constructors. Existing exhaustive `IOError` fixtures and intentional compiler
API snapshots were updated without wildcards or weakened assertions.

Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=pass. Ran `cargo build --workspace`; `cargo test --workspace`;
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D
warnings`; `SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm` (42/42); and the L3
environment/filesystem acceptance program directly under `SOLVEIG_GC_STRESS=1`.
`git diff --check` passes and no `*.snap.new` remains.

Guide/architecture/registry/library audit: clean. The driver owns schemes and
Prelude source, resolve owns editor-facing summaries, and the VM owns runtime
state plus the host boundary. Filesystem workers never receive heap values.
Runtime IO preparation and result allocation were split by concept, leaving
every touched production module below the 700-line hard limit. Registry rows
and decision #101 added. Libraries added: none.

Next: finish L3 with captured `runProcess`, `ProcessResult`, and portable
self-subprocess coverage, then add `exitWith`/`exitSuccess`/`exitFailure` with
handle flushing, sibling-thread cancellation, exit-code propagation, and
GHC-compatible cleanup/handler behavior. Keep L3 `[~]` until both pieces are
documented and all gates pass together.

### 2026-08-13 — L3 PROCESS CAPTURE SLICE DONE (L3 remains active)
Did: Added Prelude `ProcessResult = MkProcessResult Int String String`, pure
`processExitCode`/`processStdout`/`processStderr` accessors, and
`runProcess : String -> [String] -> Task ProcessResult`. The primitive builds
an inert action; the scheduler decodes its string/list operands and copies the
runtime-local cwd and environment into an owned `ProcessRequest`; the existing
bounded pool invokes `Command::output` directly with closed stdin and no shell.
The scheduler allocates strict UTF-8 output and the three-field result only
after wakeup. Non-zero status remains data; spawn/wait/decoding failures map to
the exact `RunProcessError String String` constructor. Decision #102 records
lookup, `-1` signal status, UTF-8, strict-memory, and cancellation semantics.

Added a portable self-subprocess golden. The harness substitutes the current
Cargo-built Solveig executable rather than a shell or `/bin` command. It proves
runtime environment inheritance, logical-cwd child-project lookup, exact
argument boundaries including spaces, captured stdout/stderr, zero and non-zero
status propagation, and missing-executable typed failure. Updated exhaustive
`IOError` fixtures, hover summaries, IO/Prelude/error/VM docs, intentional API
snapshots, and the type registry.

Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=pass. Ran `cargo build --workspace`; `cargo test --workspace`;
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D
warnings`; `SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm` (42/42); and the
process acceptance program directly under `SOLVEIG_GC_STRESS=1`. `git diff
--check` passes and no `*.snap.new` remains.

Guide/architecture/registry/library audit: clean. The VM owns the host process
boundary and never sends a heap value to a worker; the driver owns language
schemes/Prelude source; resolve owns editor summaries. Every touched production
module remains below 700 lines. Registry rows and decision #102 added.
Libraries added: none; `std::process` and the existing worker pool supply the
specified capture-only API.

Next: finish L3 with `exitWith`, `exitSuccess`, and `exitFailure`: flush open
output handles, interrupt sibling green threads, propagate the requested CLI
status, and run installed `finally`/`bracket` cleanup with GHC-compatible
semantics. Keep L3 `[~]` until that slice and its exit-focused CLI goldens pass.

### 2026-08-13 — L3 PROGRAM EXIT SLICE DONE (L3 complete)
Did: Added polymorphic `exitWith`, `exitSuccess`, and `exitFailure`. The
primitive constructs an inert action; the IO machine produces a distinct
`ExitStatus`/`StepOutcome::Exited`, skips typed-error and defect handlers, and
unwinds installed `finally`/`bracket` cleanup masked. An exit escaping a child
retires only that child. An exit escaping main signals each live sibling once,
drains sibling cleanup including newly spawned cleanup work, then returns the
full Solveig status through the VM and driver. The CLI alone narrows it to the
host's 32-bit status and exits. Cleanup failure/defect precedence remains
unchanged.

Fixed worker teardown so a closed completion receiver cannot bypass
`HandleTable::shutdown`; every worker now best-effort flushes its open output
handles before scoped join. Added exact-status CLI golden support and two exit
goldens covering status 23 and success, buffered stdout, main and blocked-child
cleanup, ordinary-handler bypass, unreachable code, child-only `exitFailure`,
and `exitSuccess`. Added a temp-project CLI regression proving an open
block-buffered file is flushed at status 37. Updated Prelude/API snapshots,
hover summaries, README, IO/Prelude/error/VM docs, architecture, type registry,
and decision #103.

Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=pass. Ran `cargo build --workspace`; `cargo test --workspace`;
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D
warnings`; `SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm` (42/42); and the
status-23 exit acceptance program directly under `SOLVEIG_GC_STRESS=1`.
`git diff --check` passes and no `*.snap.new` remains.

Guide/architecture/registry/library audit: clean. The VM owns exit unwinding,
scheduler shutdown, handles, and the host-status value; the driver propagates
structured status; the CLI alone changes the host process status; resolve owns
editor-facing summaries. `ExitStatus` has a registry row and no parallel error
hierarchy was added. Libraries added: none; the implementation uses the
existing continuation machine, scheduler, worker pool, and standard library.

Next: start L4 with `getMonotonicTime` and `getSystemTime`, including unit and
platform contracts plus deterministic goldens. Then add explicit `StdGen`
state with a cited published SplitMix64 implementation, pure `randomInt` and
`randomRange`, and IO only for seeding. Keep L4 `[ ]` until both time and
randomness slices are documented and all gates pass together.

### 2026-08-13 — L4 CLOCK SLICE DONE (L4 remains active)
Did: Added `getMonotonicTime : Task Int` and `getSystemTime : Task Int` as
inert, operationally total IO actions. Both return saturating nanoseconds.
Monotonic time is elapsed from the runtime-local arbitrary origin; system time
is signed from the Unix epoch. Real execution uses `Instant` and `SystemTime`,
while captured execution and `SOLVEIG_SCHED_DETERMINISTIC=1` expose the
existing scheduler-owned virtual clock for both readings, with virtual system
time beginning at the Unix epoch. No worker request, error constructor, second
clock origin, or retained heap value was introduced. Decision #104 records the
unit, range, ownership, and deterministic contracts.

Added unit coverage for real monotonic nondecrease, signed epoch conversion,
and saturation. Added an exact run golden proving that a virtual `sleep 5`
advances both public clocks by 5,000,000 nanoseconds. Updated public Prelude/IO/
VM docs, hover summaries, README, intentional compiler API snapshots, theory
references, the type registry, and exhaustive GC tracing for the nullary
actions.

Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=pass. Ran `cargo build --workspace`; `cargo test --workspace`;
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D
warnings`; `SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm` (44/44); and the
clock acceptance program directly under both `SOLVEIG_GC_STRESS=1` and
`SOLVEIG_SCHED_DETERMINISTIC=1`. `git diff --check` passes and no
`*.snap.new` remains.

Naming check: `rg "fn (get_monotonic_time|get_system_time|system_time_to_nanos|
duration_to_nanos)" crates` returns one implementation of each new function.
Guide audit: clean. Architecture: `solveig-vm` owns inert actions, host clocks,
and scheduler time; `solveig-driver` owns primitive schemes and Prelude source;
`solveig-resolve` owns editor-facing summaries. Type registry: updated the
existing `IoAction` and `TimerClock` rows; no new conceptual type was added.
Libraries added: none; Rust's standard `Instant`, `SystemTime`, and `Duration`
provide the host boundary. Deviations: none; open L4 semantics are recorded in
decision #104.

Next: finish L4 with explicit `StdGen` state. Implement and cite published
SplitMix64, seed only through `newStdGen : Task StdGen`, keep `randomInt` and
`randomRange` pure state transitions, define unbiased range behavior and
invalid-bound semantics, then add fixed-seed goldens and the full runtime gate.

### 2026-08-13 — L4 RANDOMNESS SLICE DONE (L4 complete)
Did: Added compiler-known opaque `StdGen`, the pure deterministic constructor
`mkStdGen`, inert `newStdGen : Task StdGen`, and pure `randomInt`/inclusive
`randomRange` transitions that return `Pair Int StdGen`. The runtime represents
generator state as an immediate `u64`, implements the published SplitMix64
golden-gamma/`mix64` transition, and uses Lemire multiply-high rejection for
unbiased bounded draws. Reversed bounds raise a precise `Error` defect before
consuming state. One runtime-owned `RandomSeeder` begins from its scheduler
system-clock reading; virtual/captured execution begins from zero, preserving
exact deterministic tests. The API explicitly makes no cryptographic claim.
Decision #105 records representation, signed conversion, bounds, bias,
seeding, and package choices.

Added exact unit vectors and a run golden covering fixed-seed signed integers,
inclusive ranges, two fresh deterministic generators, and caught invalid
bounds. Updated Prelude wrappers, primitive schemes and ids, compiler type/docs
metadata, intentional API snapshots, README, IO/Prelude/VM docs, architecture,
theory citations, GC action traversal, and the type registry.

Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=pass. Ran `cargo build --workspace`; `cargo test --workspace`;
`cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm` (46/46); and the randomness
acceptance program directly with both `SOLVEIG_GC_STRESS=1` and
`SOLVEIG_SCHED_DETERMINISTIC=1`. `git diff --check` passes and no
`*.snap.new` remains.

Naming/guide audit: the new generator operations and `mix64` each have one Rust
implementation; no global mutable state, hidden generator state, heap root, or
blocking work was introduced. Architecture: `solveig-vm` owns representation,
runtime seeding, transitions, and inert action execution; `solveig-driver` owns
schemes and Prelude source; `solveig-resolve` owns editor summaries. Registry:
added `StdGen` and `RandomSeeder`. Libraries added: none; the selected published
algorithms are small fixed-width integer operations, and no approved package is
needed for the deliberately non-cryptographic clock-seeded contract.

Next: implement L5, the Phase L capstone: use bounded channels to read many
files concurrently, aggregate the results, write a report, and recover from
missing inputs with `catchError`; make the example practical, deterministic,
golden-tested, and safe under GC stress.

### 2026-08-13 — L5 CAPSTONE AND TUTORIAL DONE (Phase L complete)
Did: Added `examples/log_audit`, a practical three-worker file-analysis
project. Capacity-two job and result channels provide bounded backpressure;
workers are scoped with `withThread`; producer and collector run through
`concurrently` so neither bounded side can deadlock the other. Five fixed jobs
include one missing path. Its exact `ReadFileError` becomes ordinary
`MissingLog` result data with `catchError`, while unexpected worker errors are
re-thrown. The collector receives one result per request and combines
completion-order-independent event/severity counts. It replaces one ignored
report path, reads the report back, and prints it for golden verification.
Decision #106 records the topology and determinism choices.

Rebuilt `docs/tutorial.md` as a 23-part, progressively structured guide rather
than extending the former shallow feature list. It now develops strict pure
code, domain modeling, lists, modules, aliases, higher ranks, and typeclasses
before a deep practical half covering the IO value model, do notation,
sequential traversal, CLI workflows, strict files/bytes, handles and buffering,
typed errors versus defects/interruption, cleanup ownership, the VM concurrency
model, channels/backpressure, structured cancellation, clocks/randomness,
environment/process/TCP boundaries, deterministic testing, and performance
habits. Its distinct real-world order-fulfilment worker pool is checked by the
new `tutorial_order_pipeline` run golden. Updated README, IO, and concurrency
docs to route readers to both projects and explain the capstone's ownership
choices.

Focused verification: `examples/log_audit` passes directly with
`SOLVEIG_GC_STRESS=1 SOLVEIG_SCHED_DETERMINISTIC=1`; its written report matches
the checked output; `tutorial_order_pipeline` passes in deterministic mode;
and the full run-golden suite passes with both new snapshots.

Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=pass. Ran `cargo build --workspace`; `cargo test --workspace`;
`cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
and `SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm` (46/46). `git diff
--check` passes and no `*.snap.new` remains.

Guide/architecture/registry/library audit: no production Rust or compiler
architecture changed. The project composes already-owned Prelude and VM APIs;
no new conceptual type requires a registry row. Generated output is one fixed
ignored file. Libraries added: none.

Next: begin Phase O with O1 benchmark suite and baselines. Record representative
compiler and VM workloads before making any optimization, because every later
O task is measurement-gated.

### 2026-08-13 — S1 MANIFEST AND PACKAGE LAYOUT DONE
Did: Added `solveig-package`, depending on `solveig-base` plus the plan-approved
`camino`, `serde`, and `toml` libraries; the driver also uses `camino` at the
package-path boundary. It owns strict `solveig.toml` parsing
and round-tripping, package identity/kind, canonical package roots, sorted
source-file discovery, and a deterministic path-dependency graph. Unknown
manifest keys and empty required values are rejected; missing manifests,
non-UTF-8 paths, unreadable roots, and dependency cycles have typed errors.
Decision #107 records the manifest grammar, compatibility boundary, layout,
and library choice. The package registry now includes `PackageGraph` and puts
all package-owned types in their actual crate.

Changed `Compilation::for_source_file` to select the nearest ancestor with a
`solveig.toml`; a bare `.sv` with no manifest remains a one-module project.
Manifest-backed compilation resolves `[language].entry` below `src/`, including
nested modules, while an explicitly supplied legacy root without a manifest
continues to default to `src/main.sv`. Project module naming now uses the
manifest package's `src/` root. The LSP workspace scanner uses the same
`solveig-package` discovery function and marker predicate, so compiler and
editor cannot disagree about nested roots. Added manifests to every executable
example and updated the introductory project-layout documentation without
attempting S6's full package reference.

Added focused tests for manifest round-trip, missing manifest, strict unknown
keys, cyclic path dependencies, deterministic graph contents, nearest nested
manifest selection, manifest-selected nested entry modules, and single-file
fallback, including LSP selection of two projects nested beneath a non-project
workspace root.

Suites: build=pass tests=pass fmt=pass clippy=pass gc-stress=n/a (S1 did not
touch solveig-vm, solveig-lower, or VM heap allocation). Ran
`cargo build --workspace`; `cargo test --workspace`; `cargo fmt --all --
--check`; and `cargo clippy --workspace --all-targets -- -D warnings`.

Naming/guide audit: manifest parsing, project discovery, module layout, and
dependency graph loading each have one implementation. `solveig-package`
depends on no compiler crate other than `solveig-base` and does not parse
Solveig source. No runtime or diagnostic architecture changed. No snapshot was
refreshed and no golden output changed.

Next: S2, move Prelude and initial stdlib sources into shipped `lib/` packages,
implement the locked `SOLVEIG_LIB` -> executable-relative -> embedded fallback
search order with startup tracing, and make Prelude files real/openable paths
for IDE navigation and diagnostics.

### 2026-08-13 — S2 SHIPPED PRELUDE AND STDLIB DONE
Did: Moved the compiler Prelude into the package-shaped
`lib/prelude/src/prelude/` tree and added strict `prelude` and `std` manifests.
The initial `lib/std/src/std.sv` establishes the shipped standard-library
layout without moving APIs across the Prelude/std boundary ahead of S4.

Added one shared compiler-library resolver in `solveig-package`. It selects
`SOLVEIG_LIB`, then `<current-executable-directory>/lib`, then the build-time
embedded fallback, validates selected on-disk package manifests, canonicalizes
real roots, and reports the selected path and origin through startup tracing.
The driver loads Prelude through the ordinary source provider for installed or
overridden libraries and retains embedded source bytes only as the final
single-binary fallback. Prelude `SourceMap` paths are now absolute filesystem
paths, so definition navigation produces openable file URIs. Decision #108
records the resolution, validation, URI, tracing, and S3 ownership boundaries.

Updated `just install` to copy both shipped packages beside the installed
binary and documented the install layout, override, fallback, and search order.
Added selection-precedence tests, an LSP definition test that opens the shipped
`prelude.list` file, and a subprocess-isolated `SOLVEIG_LIB` test proving that
diagnostics from a deliberately broken Prelude are published against its real
file URI. Existing Prelude cache and direct-file tests now assert shipped paths.

Suites: build=pass tests=pass fmt=pass clippy=pass gc-stress=n/a (S2 did not
touch `solveig-vm`, `solveig-lower`, or VM heap allocation). Ran
`cargo build --workspace`; `cargo test --workspace`; `cargo fmt --all --
--check`; and `cargo clippy --workspace --all-targets -- -D warnings`.
`cargo package --list --allow-dirty` includes both `lib/` package trees;
`git diff --check` passes and no `*.snap.new` remains. The `just` executable is
not installed in the verification environment, so the install recipe's shell
body was syntax-checked without performing a user installation.

Naming/guide/registry/library audit: library discovery and validation have one
implementation, and Prelude module loading shares the ordinary module builder.
Added registry rows for `LibraryLocation` and `LibraryOrigin`; no runtime type
ownership changed and no dependency was added. The remaining name-based
Prelude special case and cache are intentionally left for S3, when `PackageId`
becomes available throughout the pipeline. No snapshot or golden output
changed.

Next: S3, thread `PackageId` through the compiler and IDE pipeline, key caches
by package identity, and delete `is_compiler_prelude_module` so Prelude behavior
is derived from package metadata rather than module-name conventions.

### 2026-08-13 — S3 PACKAGE IDENTITY THROUGH THE PIPELINE DONE
Did: Made path-dependency packages part of ordinary project loading and gave
every manifest-backed module its canonical `package.module` name. Package names
must be valid Solveig module segments and unique in the graph, with a typed
collision error before source resolution. Relative source imports are
qualified within their owning package, while already package-qualified imports
remain absolute. Legacy manifest-free files retain their existing unqualified
module behavior. Decision #109 records these naming, import, URI, and cache
choices.

Threaded `PackageId` through `ModuleFile`, `ModuleTable`, `ModuleApi`, and
`TypedModuleApi`, including API filtering and retained IDE artifacts. Removed
`is_compiler_prelude_module` and made implicit-library editor classification use
`PackageKind::Implicit`. The Prelude manifest now declares its automatic
modules through `[language].implicit`; the driver applies that data to every
non-implicit package and loads `prelude.prim` through an ordinary explicit
import. The shipped std package remains outside the project until S4.

Replaced the separate `PreludeCache` and `IncrementalCache` paths with one
`PackageCache`. Each `CachedPackage` retains its package's module identities and
source hashes, while shared checked artifacts keep their established module
keys and changed-module reverse-import invalidation. Added focused coverage
showing that `library.core` from a path dependency imports successfully,
retains one package identity across the file/table/untyped/typed stages, and is
reused after a local source edit. Added duplicate-package-name and package-name
syntax tests, and extended the implicit-package reuse regression.

Suites: build=pass tests=pass fmt=pass clippy=pass gc-stress=n/a (S3 did not
touch `solveig-vm`, `solveig-lower`, or VM heap allocation). Ran
`cargo build --workspace`; `cargo test --workspace`; `cargo fmt --all --
--check`; and `cargo clippy --workspace --all-targets -- -D warnings`.
`git diff --check` passes, every forbidden Prelude/cache identifier is absent
from production Rust, every existing run golden remains byte-identical, and no
`*.snap.new` remains.

Naming/guide/architecture/registry/library audit: package graph and manifest
rules remain in `solveig-package`; project construction and incremental
compilation remain in `solveig-driver`; module identity/API ownership remains
in `solveig-resolve`; and editor-only derivation remains in `solveig-ide`.
Updated the registry for package-carrying module artifacts, `PackageCache`, and
`CachedPackage`, removing the two superseded cache rows. Libraries added: none;
the new Cargo edges only connect existing workspace crates.

Next: S4, split the tiny universally useful surface from explicitly imported
`std` modules. Apply the plan's “would every program want this name?” test,
move non-universal APIs behind `std.*`, update examples/docs/imports and their
intentional API snapshots, and verify all runtime goldens remain semantically
stable apart from explicitly authorised import/API changes.

### 2026-08-13 — S4 PRELUDE/STANDARD-LIBRARY SPLIT DONE
Did: Applied the recorded “would every program want this name in scope?” rule.
The implicit Prelude now contains fundamental data, `IO`/`Task` typed-error
sequencing, defects, console basics, numeric/comparison/show and do-notation
classes, plus the common list traversal and combination functions. Moved the
rest into thirteen explicit modules: `std.list`, `std.text`, `std.bytes`,
`std.io`, `std.fs`, `std.env`, `std.process`, `std.channel`, `std.thread`,
`std.task`, `std.time`, `std.random`, and `std.net`. Decision #110 records the
boundary and its consequences.

Loaded std as an ordinary `Dependency` package for both manifest projects and
legacy/bare-file mode, included every std module in the embedded fallback and
installable crate contents, and made std declare its Prelude path dependency.
Moved the compiler-known identities for `IOMode`/`BufferMode` to `std.io` and
`ProcessResult` to `std.process`, including runtime constructor-role decoding.
Added a focused negative/positive check proving that a moved name is unknown
without an explicit import and immediately available with one.

Migrated every example, runtime fixture, inline subprocess fixture, hover/LSP
audit, and intentional type-API snapshot to explicit imports. Runtime output
goldens remain byte-identical. Replaced the old monolithic Prelude reference
with a compact universal-surface reference, added `docs/standard-library.md`,
and updated the tutorial, IO, concurrency, and README guidance for the new
module boundary.

Suites: build=pass tests=pass fmt=pass clippy=pass gc-stress=pass. Ran
`cargo build --workspace`; `cargo test --workspace`; `cargo fmt --all --
--check`; `cargo clippy --workspace --all-targets -- -D warnings`; and
`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`. `cargo package --list
--allow-dirty` contains all thirteen std modules; `git diff --check` passes and
no `*.snap.new` remains.

Naming/guide/architecture/registry/library audit: public host/concurrency
names now have one std owner, private runtime primitives remain in
`prelude.prim`, and compiler/VM constructor identities use their public std
paths. Updated the type registry for process results and handle modes. No Rust
dependency was added because this task reorganizes existing Solveig source and
package metadata rather than introducing host functionality.

Next: S5, enforce package-kind read-only semantics in the IDE. Hover,
definition, references, and completion should continue to work in dependencies,
while rename, code actions, and formatting must refuse non-`Local` files with
clear behavior and focused tests.

### 2026-08-17 — S5 PACKAGE-AWARE IDE READ-ONLY SEMANTICS DONE
Did: Made checked `PackageKind` the sole authority for IDE-generated source
edits. Added the typed `SourceEditError` and one shared
`ensure_source_editable` query: local sources pass, dependency and implicit
library sources receive actionable refusals, and unknown files are rejected.
Decision #111 records the authority boundary, error behavior, and Phase T
formatter integration requirement.

Rename now resolves and checks its complete declaration/reference set before
returning edits. If even one target belongs to a non-local package, prepare
rename and rename reject the entire operation rather than returning a partial
workspace edit; the LSP exposes that refusal as `RequestFailed`. Code actions
are filtered unless every edit is local. The Phase T formatter does not exist
yet, so its S5 acceptance boundary is the same public editability query it is
required to call when implemented.

Added a path-dependency integration fixture proving hover, goto-definition,
references, and completion remain available in dependency source while local
to dependency rename, dependency code actions, dependency formatting
permission, and implicit-library formatting permission are refused. The test
also proves local code actions remain available and cannot contain a non-local
edit. Added focused LSP error-message coverage. Logged the separately
discovered `(::)` expression-position limitation in Backlog; no parser or
Prelude behavior was changed in S5.

Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=n/a (S5 did not touch runtime, lowering, or heap allocation)
cst-roundtrip=pass. Ran `cargo build --workspace`; `cargo test --workspace`;
`cargo fmt --all -- --check`; and
`cargo clippy --workspace --all-targets -- -D warnings`. Runtime run goldens
remain byte-identical, `git diff --check` passes, and no `*.snap.new` remains.

Naming/guide/architecture/registry/library audit: edit policy has one owner in
`solveig-ide`; `solveig-lsp` only converts the typed refusal at the protocol
boundary. Added the `SourceEditError` registry row. Added the directly used,
LIBRARIES-approved `thiserror` edge to the error-owning IDE crate; it was
already present transitively in the lockfile. No other library or workspace
dependency edge changed. The user's unrelated `.gitignore` edit was preserved.

Next: S6, write `docs/packages.md` as the practical package reference: manifest
fields, source layout, path-only dependency resolution, `lib/` search order,
the Prelude/std split, IDE read-only behavior, and the deliberately absent
registry, version resolution, and lockfile. This completes Phase S.

### 2026-08-17 — S6 PACKAGE DOCUMENTATION AND PHASE S EXIT DONE
Did: Added `docs/packages.md` as the complete practical package reference. It
starts with a runnable minimal package, distinguishes manifest module selection
from the CLI definition entry, specifies file-to-module naming, documents
relative local imports and package-qualified dependency imports, and gives a
complete two-package path-dependency example. The manifest reference covers
all current fields, strict unknown-key rejection, package-name constraints,
version metadata, the Prelude-only `language.implicit` field, and the fact that
dependency keys are not namespace aliases.

Documented recursive canonical path resolution, cycle/name-collision failures,
per-package reuse, nearest-manifest editor discovery, manifest-free scratch
compatibility, the Prelude/std boundary, the exact `SOLVEIG_LIB` →
executable-relative `lib/` → embedded fallback order, installation layout,
IDE read-only behavior, and the deliberately absent registry, version solver,
lockfile, and non-path dependency sources. Added troubleshooting for the common
manifest, entry, graph, library-root, and edit-refusal failures.

Corrected the README and tutorial to show the recommended `src/main.sv` plus
`language.entry = "main"` layout and the actual package-qualified module names.
Linked the package reference from README, tutorial, Prelude, and standard
library docs. `cargo package --list --allow-dirty` includes `docs/packages.md`
and both shipped `lib/` package trees.

The documentation audit found one real limitation: ordinary path dependencies
become locally editable when opened as the root, but shipped Prelude/std retain
their compiler roles and IDE protection. Decision #112 corrects the overly
broad wording of #111, and Backlog now owns separating compiler import role
from editor ownership. S6 documents manual compiler-library editing accurately
and does not change package semantics.

Phase S exit audit: manifest-driven discovery and path dependencies are live;
Prelude/std ship with real paths and openable definition targets; the old
`is_compiler_prelude_module` and `PreludeCache` identifiers are absent; caching
is per package; the Prelude/std split and IDE mutation boundary are covered by
the full suite.

Suites: run=pass diag=pass unit=pass fmt+clippy=pass core-lint=pass
gc-stress=n/a (S6 changed documentation only) cst-roundtrip=pass. Ran
`cargo build --workspace`; `cargo test --workspace`;
`cargo fmt --all -- --check`; and
`cargo clippy --workspace --all-targets -- -D warnings`. Runtime goldens remain
byte-identical, `git diff --check` passes, and no `*.snap.new` remains.

Naming/guide/architecture/registry/library audit: no Rust item, module, type,
dependency edge, or algorithm was added. Package ownership remains in
`solveig-package`, orchestration in `solveig-driver`, and edit policy in
`solveig-ide`; documentation describes those existing boundaries. Type
registry unchanged. Libraries added: none.

Next: T1, start Phase T by introducing `solveig-fmt` and building CST-backed
layout documents with the plan-approved `pretty` crate. Formatting must reuse
the existing syntax tree and S5 editability boundary; it must not become a
second parser or source-position path.

### 2026-08-17 — O1 BENCHMARK SUITE AND BASELINES DONE
Did: Added two Criterion 0.7 harnesses at the workspace root without adding a
benchmark-only production API. `benches/vm.rs` measures a prebuilt bytecode
arithmetic/dispatch loop and a rooted 100,000-object allocation/GC loop through
`Machine::exec_compiled`. `benches/language.rs` drives a normal Solveig package
through the public driver API with warm package caching and covers all seven O1
categories: list allocation, concrete `Int` arithmetic, capturing higher-order
calls, ADT pattern traversal, text/bytes operations, worker-backed file IO, and
bounded-channel throughput. Every case compares its complete deterministic
result before Criterion samples it. The file case reads one fixed source file
and creates no outputs, so repeated runs do not grow the workspace.

Recorded the machine, method, commands, workload definitions, confidence
intervals, selective-run policy, capacity methodology, and the scratchpad's
million-element heap-limit behavior in `docs/benchmarks.md`; linked it from the
README. Decision #113 records the owner-approved Criterion choice and the rule
that affected cases run during optimization while the full statistical suite
is reserved for baselines, cross-cutting changes, and the Phase O exit gate.

Baseline machine: Apple M2 MacBook Air, 8 cores, 16 GB, macOS 26.3.1 arm64,
rustc/cargo 1.96.1. Criterion point estimates from the single required full
run: VM arithmetic 15.202 ms; VM allocation/GC 8.515 ms; language allocation
40.853 ms; arithmetic 129.02 ms; closures 97.120 ms; patterns 120.83 ms;
string/bytes 46.932 ms; cached small-file IO 20.378 ms; channels 36.001 ms.
The documentation retains the complete confidence intervals and interpretation
limits. No optimization was made in O1.

Suites: benchmark-result validation=pass baseline=recorded build=pass
tests=pass fmt=pass clippy=pass gc-stress=pass. Ran both harnesses with `--list`
for deterministic result validation, then exactly one full
`cargo bench --bench vm --bench language` baseline. Ran
`cargo build --workspace`; `cargo test --workspace`; `cargo fmt --all --
--check`; `cargo clippy --workspace --all-targets -- -D warnings`; and
`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`. `git diff --check` passes and
no golden output changed.

Naming/guide/architecture/registry/library audit: benchmark orchestration stays
at the root and consumes the driver/VM public surfaces according to their
existing responsibilities; no compiler crate, public item, runtime type, or
algorithm was added. TYPE_REGISTRY is unchanged. Added owner-approved Criterion
0.7 as a development-only dependency; its transitive dependencies do not enter
Solveig production crates. Direct `solveig-ast` and `solveig-vm` development
edges expose existing workspace types to the VM harness.

Next: O2, specialize fully concrete evidence during lowering. First rerun only
`language/arithmetic` immediately before the change, then prove concrete
Prelude primitive arithmetic emits direct primitive instructions with no
dictionary projection, preserve behavioral goldens, and record the focused
before/after interval. Do not rerun the complete statistical suite unless the
implementation becomes cross-cutting.

### 2026-08-17 — O2 DICTIONARY SPECIALIZATION DONE
Did: Lowering now gives every instance method a stable direct global. Runtime
dictionaries reference those globals, so the implementation body remains
single-owned, while a fully concrete `Ev::Inst` method selection bypasses
dictionary construction and projection. Evidence containing a free variable
retains the existing generic dictionary path. Saturated instance methods that
are exact parameter-for-parameter builtin forwarders lower further to primitive
IR; concrete `Int` equality, addition, subtraction, multiplication, ordering,
and negation therefore emit their existing VM integer instructions directly.
Other exact builtin forwarders emit `CallBuiltin` directly. The recognition is
identity- and structure-based rather than display-name-based.

Added a lowering test covering both the concrete direct-global path and the
free-evidence projection fallback. Added an inline bytecode golden for concrete
`Int` arithmetic that fixes the expected `Binary Plus`, `Binary Mult`, and
`Binary Equal` instruction sequence and contains no dictionary projection. All
behavior goldens remained byte-identical.

Measurement: the focused `language/arithmetic` workload immediately before O2
was [126.09 ms, 126.33 ms, 126.67 ms]. After O2 it was [46.211 ms, 46.521 ms,
47.041 ms], a 63.17% reduction in point-estimate time and 2.72x throughput
improvement. The deterministic result remained 1701658789. Per owner policy,
only the affected benchmark ran; the complete statistical suite did not.

Suites: focused-benchmark=pass build=pass tests=pass fmt=pass clippy=pass
gc-stress=pass. Ran `cargo bench --bench language -- language/arithmetic` once
before and once after the implementation; `cargo build --workspace`; `cargo
test --workspace`; `cargo fmt --all -- --check`; `cargo clippy --workspace
--all-targets -- -D warnings`; and `SOLVEIG_GC_STRESS=1 cargo test -p
solveig-vm`. `git diff --check` passes.

Naming/guide/architecture/registry/library audit: concrete evidence and
dictionary desugaring stay in `solveig-lower`, whose responsibility is checked
core to VM-oriented IR. The pass consumes existing `Ev` and builtin identities;
it adds no checker or VM semantics and no second implementation of evidence
solving. `PrimitiveForwarder` is recorded in TYPE_REGISTRY as private O2
lowering metadata. No dependency was added and LIBRARIES.md is unchanged.

Next: O3 measurement first. Inspect representative post-O2 bytecode/profile
data to quantify remaining dictionary passing at concrete constrained-function
call sites. Implement specialization with a size budget only if the residue is
meaningful; otherwise record the measurement and explicitly skip O3 as the task
requires. Do not run the full benchmark suite for this measurement unless the
evidence shows O3 would be cross-cutting.

### 2026-08-17 — O3 CONSTRAINED-FUNCTION SPECIALIZATION DONE
Did: Added paired language benchmarks for a user-defined `Num a` addition
helper called at `Int` and its equivalent monomorphic `Int` helper. The required
pre-change measurement found meaningful residue: the generic helper measured
[53.029 ms, 53.566 ms, 54.300 ms], versus [34.073 ms, 34.617 ms, 35.381 ms]
for the concrete control, making dictionary-passing code about 55% slower.

`solveig-lower` now requests and reuses specialized globals when a checked
function receives its complete set of fully concrete evidence arguments. The
specialized clone lowers the original checked core with its leading evidence
binders substituted, so recursive calls reuse the registered clone and O2 can
turn concrete method calls inside it into direct methods or primitive IR. Type
arguments are erased from specialization keys because they have no runtime
representation; `DefId` and runtime evidence retain semantic identity.

The deterministic budget admits bodies of at most 128 core expression nodes,
at most four variants per function, and at most 64 variants per program. A
rejected request keeps the generic call and cannot fail compilation. Decision
#114 records these limits and their fallback. The checker and lowering now use
one `solveig-ast` evidence-application-spine query rather than duplicate that
structural operation.

Measurement: after O3, `language/constraint_generic` measured [34.880 ms,
34.963 ms, 35.042 ms], a 34.73% reduction in point-estimate time and 1.53x
throughput improvement. The post-change monomorphic control measured [34.046
ms, 35.000 ms, 36.609 ms] with no statistically detected change, so the
specialized generic path reached control performance. Both cases retained the
exact result 20000100000. Per owner policy, only the two O3 cases ran; the full
benchmark suite did not.

Tests: the bytecode golden proves the specialized user helper takes only its
two value arguments and emits `Binary Plus`, with no dictionary parameter or
projection. Lowering unit coverage fixes all three budget boundaries. Existing
behavior goldens, including user-defined classes and constrained recursive
functions, remained byte-identical.

Suites: focused-benchmark=pass build=pass tests=pass fmt=pass clippy=pass
gc-stress=pass. Ran `cargo bench --bench language -- language/constraint_`
once before and once after implementation; `cargo build --workspace`; `cargo
test --workspace`; `cargo fmt --all -- --check`; `cargo clippy --workspace
--all-targets -- -D warnings`; and `SOLVEIG_GC_STRESS=1 cargo test -p
solveig-vm`. `git diff --check` passes.

Naming/guide/architecture/registry/library audit: specialization remains in
`solveig-lower`, the owner of checked-core to IR transformation and dictionary
desugaring. `solveig-ast` owns the single pure structural query over its core
term data; `solveig-check` consumes it for linting. No checker inference or VM
semantics changed. `ConstrainedFunction` and `FunctionSpecialization` are
recorded in TYPE_REGISTRY. No dependency was added; LIBRARIES.md is unchanged.

Next: O4 interpreter dispatch hygiene. Treat its opcode representation, global
slot inline cache, static zero-capture closures, and const size assertions as
separately measured sub-items rather than one unmeasured rewrite. Begin by
capturing the smallest relevant focused baseline for the first item; do not run
the complete benchmark suite after every sub-item.

### 2026-08-17 — O4 INTERPRETER DISPATCH HYGIENE DONE
Did: Fixed `Instr`'s discriminant representation to `u8` and added compile-time
guards that reject either `Instr` or `Value` growing past 16 bytes; both are 16
bytes on the baseline target. The existing trusted instruction fetch now has
the planned explicit `debug_assert` before its release-mode unchecked pointer
read. A runtime owns a patchable copy of chunk instructions plus a dense
evaluated-global value array. Once a `LoadGlobal` site observes a published
slot, it rewrites itself to `LoadGlobalCached`, whose release path loads the
GC-traced dense value without repeating the global lifecycle match. Decision
#115 records why bytecode artifacts remain immutable and why both value stores
remain in the single root traversal. Runtime startup also normalizes any
externally supplied cached opcode, preserving the proof boundary for public
hand-built bytecode.

Audit: unchecked fetch and static zero-capture closure values were already
present before O4, so this task preserved and measured them rather than claiming
new implementations. Added a nested-lambda regression proving zero captures
produce `FunctionRef`, plus language and VM benchmark workloads for static
closures and repeated globals. Added runtime tests proving the instruction is
patched and a cached heap global remains valid after moving nursery collection.

Measurements, separately as required:

- `repr(u8)` plus size guards: `vm/arithmetic_dispatch` was [15.263 ms,
  15.346 ms] (15.295 ms estimate) before and [15.333 ms, 15.430 ms]
  (15.376 ms) after; no statistically detected change. `Value=16` bytes and
  `Instr=16` bytes.
- Bounds-free fetch: the controlled checked variant was [15.055 ms, 15.114 ms]
  (15.084 ms); the retained debug-asserted unchecked path was [14.997 ms,
  15.026 ms] (15.009 ms), 0.50% lower by point estimate and below the practical
  noise threshold.
- Global inline cache: `vm/global_load` fell from [15.984 ms, 16.184 ms]
  (16.052 ms) to [15.218 ms, 15.408 ms] (15.323 ms), 4.54% less time.
- Static zero-capture closures: a controlled allocating path was [35.784 ms,
  35.978 ms] (35.875 ms); the retained `FunctionRef` path was [33.927 ms,
  33.987 ms] (33.955 ms), 5.35% less time and 200,000 allocations avoided.

Per owner policy, only the affected benchmark filters ran; the full statistical
suite remains reserved for the Phase O exit gate.

Suites: focused-benchmark=pass build=pass tests=pass fmt=pass clippy=pass
gc-stress=pass. Ran the focused VM arithmetic/global-load and language
static-closure cases; `cargo build --workspace`; `cargo test --workspace`;
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D
warnings`; and `SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`. All 48 VM tests
pass under GC stress, `git diff --check` passes, and no golden output changed.

Naming/guide/architecture/registry/library audit: runtime instruction patching,
global state, and GC rooting remain inside `solveig-vm`; closure conversion
retains its existing `solveig-lower` ownership. `Instr`, `Value`, `GlobalSlot`,
and `Runtime` registry entries now state their O4 invariants. No dependency was
added and LIBRARIES.md is unchanged.

Next: O5 superinstructions, measurement first. Profile instruction-pair and
triple frequency across the representative suite, select only combinations the
data supports, and capture focused before/after dispatch numbers. Do not guess
the fused set and do not run the complete statistical suite merely to time each
candidate; the full suite still belongs to the Phase O exit gate.

### 2026-08-20 — O5 PROFILE-SELECTED SUPERINSTRUCTIONS DONE
Did: Added a temporary runtime-owned instruction profile and ran one
correctness-validation execution of every VM and language benchmark with
`SOLVEIG_PROFILE_INSTRUCTIONS=1 cargo bench --bench vm --bench language --
--list`. The profile counted only dynamically consecutive offsets in the same
chunk, so reported sequences were eligible for fall-through fusion rather than
merely adjacent in an aggregate trace. It was removed after selecting the
instruction set; no profiling state or environment-variable behavior remains
in production.

The retained set follows the dominant fusible shapes: local/integer/binary
(3,780,255 dynamic triples), two-local/binary (910,000 triples),
local/known-call (1,508,697 pairs), and two-local/known-call (450,008 triples).
Generic calls, builtin calls, and tail calls had lower counts and gained no
variants. The closure-IR bytecode emitter recognizes typed expression shapes
directly instead of running a later peephole rewrite, so existing resolved jump
targets and source-offset tables need no remapping. General stack instructions
remain the fallback.

`solveig-vm` now executes `BinaryLocalInt`, `BinaryLocals`,
`CallKnownLocal`, and `CallKnownLocals`. Integer variants share one arithmetic
implementation with `Binary`. Known-call variants retain the existing safe
point, then copy the relocated local roots to the argument stack, preserving
moving-GC and evaluation-order semantics. Dumps expose each fused operand, and
the VM arithmetic harness uses the same fused forms produced by source
lowering. A unit regression proves all four forms are emitted and execute;
the O3 bytecode snapshot now records its fused concrete addition.

Measurements: the focused `vm/arithmetic_dispatch` estimate fell from 15.167
ms to 8.191 ms (46.00% less time), `language/arithmetic` from 47.631 ms to
41.599 ms (12.66%), and `language/patterns` from 69.012 ms to 64.665 ms
(6.30%). A controlled subtraction build disabled only known-call fusion while
keeping binary fusion; patterns rose to 67.166 ms, a statistically detected
3.87% regression, so the call family independently earns its opcode surface.
Only these focused statistical cases ran after the one validation/profile
pass; the complete statistical suite remains reserved for the Phase O exit
gate.

Suites: profile-validation=pass focused-benchmark=pass build=pass tests=pass
fmt=pass clippy=pass gc-stress=pass. Ran `cargo build --workspace`; `cargo test
--workspace`; `cargo fmt --all -- --check`; `cargo clippy --workspace
--all-targets -- -D warnings`; and `SOLVEIG_GC_STRESS=1 cargo test -p
solveig-vm`. All 49 VM tests pass under GC stress, `git diff --check` passes,
and no `.snap.new` output remains.

Naming/guide/architecture/registry/library audit: instruction selection,
emission, execution, and dumping stay in `solveig-vm`; helper names are unique,
the changed production modules remain within their applicable CODE_GUIDE
limits, and the interpreter fast path allocates nothing new. The existing
`Instr` registry row records the profile-selected forms and the enum remains
within its 16-byte guard. Decision #116 records the selection and emission
boundary. No dependency was added and LIBRARIES.md is unchanged.

Next: O6 `smallvec` on hot small collections, measurement first. Instrument
representative predicate arguments, quantifier lists, closure captures, and
application spines to measure their length distributions and allocation cost.
Add a dependency or migrate a collection only if the focused evidence shows a
worthwhile gain; otherwise record the result and leave `Vec` in place. The O6
exit also completes Phase O, so run the full statistical suite only after that
decision and all required gates pass.

### 2026-08-20 — O6 PROFILED SMALL LOWERING COLLECTIONS DONE; PHASE O DONE
Did: Added a cold `language/compiler_pipeline` benchmark that creates a fresh
`Compilation`, checks and lowers the complete language benchmark package,
starts the VM, and evaluates a trivial integer entry. This exposes compiler
allocation work that the existing warm-cache, runtime-heavy cases obscure. Its
pre-change estimate was 69.533 ms.

A temporary pass-owned structural profile ran once and was then removed. All
107 predicate argument vectors had length one. Quantifier vectors were 211
empty, 44 length one, 28 length two, 17 length three, and three length four.
Application spines were 261 length one, 300 length two, 30 length three, four
length four, and nine length six. Closure capture sets were 34 empty, 24 length
one, 12 length two, five length three, and one length four.

Representation measurement prevented a broad mechanical conversion. `Ty` is
56 bytes, so `SmallVec<[Ty; 1]>` is 72 bytes versus `Vec`'s 24; a two-slot
quantifier `SmallVec` is 80 bytes. Changing persistent closure argument fields
would grow every `CCExpr` from 40 to 48 bytes. Predicate, quantifier, and
persistent closure-IR fields therefore stay as `Vec`.

Added `smallvec` 1.15.2 directly to `solveig-lower` only. Closure conversion
uses two inline slots for its transient application-spine and ordered
capture-source work vectors. On the profiled package this avoids 597 heap
allocations without enlarging any retained IR node. The focused cold estimate
fell to 66.321 ms, 4.62% less time. A four-slot controlled build measured
67.156 ms and showed no statistically detected improvement over two slots, so
the smaller form was restored. Decision #117 records the capacity and corrects
the stale LIBRARIES owner from the consuming VM to `solveig-lower`, which owns
closure conversion.

Phase exit benchmark: after the required gates, ran the complete `cargo bench
--bench vm --bench language` suite once. Against O1 point estimates, exit times
are 42.70% lower for VM arithmetic, 65.61% lower for source arithmetic, 66.61%
lower for closures, 46.31% lower for patterns, and 10.11% lower for channels;
file IO is effectively unchanged. `docs/benchmarks.md` records every exit
confidence interval, including the new cold compiler case and noisy cases that
must not support small claims.

Suites: profile=pass focused-benchmark=pass phase-exit-benchmark=pass
build=pass tests=pass fmt=pass clippy=pass gc-stress=pass. Ran `cargo build
--workspace`; `cargo test --workspace`; `cargo fmt --all -- --check`; `cargo
clippy --workspace --all-targets -- -D warnings`; and
`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`. All 49 VM tests pass under GC
stress, behavior goldens remain byte-identical, `git diff --check` passes, and
no `.snap.new` output remains.

Naming/guide/architecture/registry/library audit: `solveig-lower` owns the two
changed work vectors as part of core-to-closure-IR transformation. No type or
public representation changed, so TYPE_REGISTRY needs no row. The sole new
direct package edge is approved, measured, recorded in LIBRARIES/decision
#117, and already existed transitively in Cargo.lock. The final diff adds no
profiling state, environment-variable behavior, unsafe code, interpreter-path
allocation, or duplicate collection algorithm.

Next: T1 document construction from the CST, the first unchecked task. Read
PHASE_T and the formatter references, then build `solveig-fmt` around the
approved `pretty` package. T3 is a hard round-trip/idempotence gate, so T1 must
preserve token/comment ownership rather than inventing a second parser or
source reconstruction path.

### 2026-08-20 — D10 EXPLICIT INSTANCE METHOD EQUATION GROUPS DONE
Did: Extended explicit `instance` methods with the same adjacent equation-group
syntax and pattern parameters already supported by top-level functions.
`solveig-syntax` now lowers method parameters to the existing
`SurfacePattern`; `solveig-resolve` shares one adjacency/arity validator and
one match-construction path across top-level and instance equations. Each group
still becomes one checked method and one runtime dictionary entry. Class
default bodies remain single definitions, and instance-local method signatures
remain deferred by owner request and Decision #118.

The IDE now associates every instance equation with its checked match arm.
Constructor patterns, binders, wildcards, body references, expression hovers,
completion scope, semantic tokens, and inlay traversal retain source-accurate
facts. The new group-specific walkers live in focused child modules instead of
growing the existing oversized inlay/position modules further.

Coverage: added a recursive nested-list instance execution test; a runtime
golden covering source-order fallthrough and multi-argument patterns;
structured diagnostics for arity mismatch, noncontiguous equations, and
repeated binders; a multi-column non-exhaustiveness golden; an unreachable
equation warning golden; CST lossless coverage; and exact hover assertions for
constructors, binders, wildcards, and equation-body references. Updated the
tutorial with practical instance equations and the current signature/default
boundaries.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all run/diagnostic/warning/CST/editor goldens);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); gc-stress=pass (`SOLVEIG_GC_STRESS=1 cargo test
-p solveig-vm`, 49 tests). `git diff --check` passes and no `.snap.new` output
remains. Per owner policy, no benchmarks ran because this task changed no
performance machinery.

Naming/guide/architecture/registry/library audit: syntax owns CST/surface AST,
resolve owns equation grouping and name binding, check continues to own the
shared Maranget coverage analysis, and IDE owns source facts. The shared
helpers have one production definition each, no second parser/checker/grouping
algorithm was added, and the final-state workspace passes strict clippy. No
struct or enum was added, so TYPE_REGISTRY is unchanged. No dependency was
added and LIBRARIES.md is unchanged.

Next: T1 document construction from the CST remains the first unchecked plan
task. Instance-local method signatures are intentionally later work and need
their design discussion before implementation, as requested by the owner.

### 2026-08-20 — U1 CORE OPERATOR AND PRELUDE CONTRACT DONE
Did: Routed ordinary operator spellings through the generic syntax path and
removed their spelling-specific lexer/fixity cases. Prefix minus, tight dot,
grammar punctuation, and list cons remain the documented syntax exceptions.
Expression `(::)` and cons sections now resolve to the canonical `Cons`
constructor identity, including hover/navigation, so point-free cons is not a
Prelude wrapper.

Rebuilt the implicit Prelude into focused `typeclasses`, `function`, `control`,
`show`, and `instances` modules. The hierarchy is now `Eq -> PartialOrd -> Ord`,
`Num -> Fractional`, `Functor -> Applicative -> Monad`, and `Semigroup ->
Monoid`, with independent `Show`. Operators are ordinary aliases for canonical
methods and functions: `<$>`, `<*>`, `<*`, `*>`, `>>=`, `>>`, `<>`, `.`, and
`$`; `combine` is the sole Semigroup method. Prelude instances use equation
groups for structural pattern matching and include lawful Maybe/List/Pair,
Either/Result, String, IO, and primitive coverage.

Float implements Eq and PartialOrd but not Ord. NaN yields `Nothing` from
`partialCompare`; ordinary relations are false when unordered. The new
`floatTotalCompare` primitive exposes deterministic IEEE total ordering only
through explicit `totalCompareFloat`. Numeric classes remain
representation-independent for a future BigInt.

Package ownership now defines orphan status, enabling a focused instance
module without suppressing genuine cross-package orphan warnings. Added a
point-free runtime golden, generic-operator lexer coverage, canonical Cons IDE
hover coverage, package-boundary warning coverage, embedded-library coverage,
and refreshed intentional CST/type snapshots. Updated Prelude, tutorial,
package, diagnostic, and README documentation.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all run/diagnostic/warning/CST/editor goldens);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); gc-stress=pass (`SOLVEIG_GC_STRESS=1 cargo test
-p solveig-vm`, 49 tests). Benchmarks were intentionally not run: U1 makes no
performance claim and owner policy reserves them for needed measurements.

Naming/guide/architecture/registry/library audit: syntax retains syntax and
fixity ownership; resolve owns canonical Cons reification and package-aware
instance classification; checker consumes resolved orphan status; VM owns the
single appended builtin id 114. `InstanceDefinition::is_orphan` is recorded in
TYPE_REGISTRY. Embedded Prelude fallback modules mirror the manifest. No Rust
dependency, unsafe code, duplicate algorithm, or parallel legacy Prelude API
was added.

Next: U2 standard-library foundations and collections. Audit existing `std.*`
names and safety contracts first, then choose measured representations for
Vector, ordered Map/Set, and Queue before promising indexed or asymptotic
performance. Rewrite affected std instances with equation groups where they
make pattern dispatch clearer.

### 2026-08-20 — U2 COLLECTION FOUNDATIONS DONE; U2 REMAINS IN PROGRESS
Did: Added four explicit std modules: a persistent height/size-cached AVL
sequence `Vector`, a persistent height/size-cached AVL ordered `Map`, a lawful
unit-valued ordered `Set`, and Okasaki's two-list `Queue`. Public partial
index/update/dequeue operations return `Maybe`; traversals are deterministic;
Map duplicate construction keeps the last value; Set removes duplicates.
Vector and Map Functor methods use equation groups for structural dispatch,
while naturally single-equation lawful instances remain direct.

Representation measurement: retained permanent, result-validating Criterion
controls in the language benchmark. Vector indexed reads measured 41.784 ms
versus 167.95 ms for list indexing (4.02x); AVL Map lookup measured 51.585 ms
versus 151.44 ms for an association list (2.94x); two-list Queue measured
33.429 ms versus 83.304 ms for append-list FIFO (2.49x). Only these six focused
filters ran. The full benchmark suite remains reserved for U5.

Coverage/docs: added one end-to-end collection golden covering safe indexing,
persistent update, Functor traversal, ordered Map lookup/deletion, Set
union/intersection/difference, and FIFO dequeue. The benchmark validations add
1,024-element indexed/lookup coverage and a 1,000-element queue workload.
Updated the standard-library guide, benchmark record, THEORY references, public
API snapshots, and Decision #121. No Rust dependency or VM/compiler type was
added, so LIBRARIES and TYPE_REGISTRY are unchanged.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all run/type/editor goldens); fmt=pass (`cargo fmt
--all -- --check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); gc-stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 49
tests). `git diff --check` passes and no `.snap.new` output remains.

Next: continue U2 with the existing std API and IO safety consolidation. Fix
non-positive list/count contracts, make whole-input allocation limits explicit,
add bounded file/process convenience where the runtime can enforce the bound,
and close the child-process cancellation/resource-cleanup gap before marking U2
complete.

### 2026-08-20 — U2 BOUNDED FILE INPUT AND COUNT CONTRACTS DONE; U2 REMAINS IN PROGRESS
Did: Added `readFileLimited : String -> Int -> Task String` and
`readFileBytesLimited : String -> Int -> Task Bytes` while retaining the
existing unrestricted convenience readers for trusted small inputs. Limits are
enforced inside the blocking worker while the file is read: the runtime reads
at most `maximum + 1` bytes, rejects negative or host-unrepresentable limits,
and reports invalid/exceeded limits through the existing
`ReadFileError path message` vocabulary. Text limits count UTF-8 bytes. This
avoids the file-size metadata race and does not add a second error hierarchy.

Normalized `std.list.take` and `std.list.drop` so every non-positive count is
treated as zero. The count check precedes list inspection, preserving lazy
behavior for `take n xs`/`drop n xs` when `n <= 0`. Extended deterministic run
goldens with exact-bound byte/text success, overflow and negative-limit typed
failures, and negative list counts. Refreshed compiler-known public type
snapshots and documented bounded versus unrestricted whole-input allocation in
the IO, error, standard-library, tutorial, registry, and decision records.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all run/type/editor goldens); fmt=pass (`cargo fmt
--all -- --check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); gc-stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 49
tests). Benchmarks were intentionally not run: the slice makes a boundedness
and correctness claim rather than a speed claim, and owner policy reserves
benchmarks for needed measurements.

Naming/guide/architecture/registry/library audit: `std.io` owns the public
path-first APIs; compiler primitives only provide their mechanism; inert
`IoAction` values retain the optional scalar limit with the path until the
scheduler creates a VM-free `IoRequest`; the existing bounded blocking pool
owns host reads and size enforcement. Builtin ids 115 and 116 are appended.
No dependency, unsafe code, new production type, duplicate reader algorithm,
or parallel error vocabulary was added. TYPE_REGISTRY descriptions for the
changed existing IO boundary types were updated.

Next: finish U2's process/runtime safety slice. Replace unbounded strict child
output capture with an explicit bounded convenience contract, make a killed or
cancelled Solveig task terminate and reap its owned child process instead of
merely discarding the eventual completion, and prove cleanup/cancellation with
deterministic coverage before the final U2 API audit.

### 2026-08-20 — U2 BOUNDED PROCESS CAPTURE AND CHILD CLEANUP DONE; U2 REMAINS IN PROGRESS
Did: Added `runProcessLimited : String -> [String] -> Int -> Task ProcessResult`
while retaining `runProcess` as the explicitly unrestricted convenience API for
trusted, bounded child output. The limit applies independently to stdout and
stderr bytes, is checked before UTF-8 decoding, accepts an exact-bound stream,
and reports negative, host-unrepresentable, or exceeded limits through the
existing `RunProcessError` vocabulary.

Reworked strict process capture so one blocking worker retains sole ownership
of each live `Child`. Scoped readers drain stdout and stderr concurrently to
avoid pipe deadlock; bounded readers retain at most the requested bytes plus a
one-byte overflow probe. The worker polls an explicit cancellation signal and
child status, and every cancellation, capture failure, or subsystem shutdown
terminates and reaps the owned direct child before completion. Scheduler task
interruption now signals active process work instead of merely tombstoning and
discarding its eventual result. Descendant process-tree ownership remains
explicitly outside the current direct-child contract.

Coverage/docs: extended the process golden with exact-bound success, overflow,
and negative-limit typed failure. Added a deterministic VM regression whose
real child process publishes a ready marker and would later publish a survivor
marker; interruption observes readiness, kills/reaps the child, discards the
cancelled completion, unwinds with `Killed`, and proves the survivor marker was
never written. Refreshed public type snapshots and documented limits,
concurrent pipe draining, direct-child ownership, interruption, and shutdown
cleanup in the IO, error, standard-library, tutorial, VM, registry, and
decision records.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all run/type/editor goldens and the process cleanup
regression); fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo
clippy --workspace --all-targets -- -D warnings`); gc-stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 50 passed and one child fixture
ignored). Benchmarks were intentionally not run: this slice makes boundedness,
deadlock-avoidance, and cleanup claims rather than a speed claim, and owner
policy reserves benchmarks for needed measurements.

Naming/guide/architecture/registry/library audit: `std.process` owns the public
API; compiler primitive id 117 only constructs the inert action; the scheduler
owns cancellation registration; the bounded blocking worker owns the host
child, pipe readers, termination, and reaping. `IoWork` now distinguishes
ordinary requests from process work, and the private `ProcessSignal` boundary
is registered in TYPE_REGISTRY. No dependency, unsafe code, new public error,
duplicate capture algorithm, or child handle stored in VM state was added.

Next: perform U2's final API and acceptance audit across bytes, text, list, IO,
filesystem, process, environment, time, random, task/thread/channel/network,
Vector, Map, Set, and Queue. Reconcile any remaining naming, argument-order,
typed-error, boundedness, or resource-cleanup inconsistency; add only missing
deterministic coverage and documentation; then mark U2 complete. Benchmarks
remain the U5 phase gate unless this audit uncovers a performance claim that
needs measurement.

### 2026-08-20 — U2 FINAL API AND ACCEPTANCE AUDIT DONE; U2 COMPLETE
Did: Mechanically audited every `std` module for names, argument order,
partiality, typed failures, allocation bounds, cancellation, and resource
ownership. Kept established domain-appropriate ordering: sequence/byte
operations take their collection first, ordered Map/Set operations take their
key or element first and collection last, and IO acquisition takes identifying
arguments before the use callback. No cosmetic rename or parallel
compatibility API was added.

Closed the remaining public precondition leaks. `std.list.range start end` is
now half-open and `rangeInclusive start end` is explicitly inclusive; both are
empty for descending bounds and the shared descending builder stops before
subtracting past `Int` minimum. `std.random.randomRange` now returns `Nothing`
for reversed bounds and `Just (MkPair value nextGenerator)` for valid inclusive
bounds instead of raising a defect. `std.channel.newBoundedChan` validates the
supported positive `u32` capacity range and raises the new typed
`InvalidChannelCapacity capacity` `IOError` before constructing the internal
primitive action.

Added `withConnection`, `withListener`, and `withAcceptedConnection` as
bracketed TCP ownership scopes plus `closeListener` for raw listen results.
The socket golden now uses the scoped API, so listeners and connections close
after success, typed failure, defect, or interruption through the already
proved `bracket` path. Existing file/handle, socket chunk, whole-file bounds,
process capture bounds, process cancellation/reaping, environment, clocks,
tasks, channels, Vector, Map, Set, and Queue contracts required no further
mechanism changes.

Coverage/docs: capacity coverage now distinguishes zero, negative, and
host-oversized typed failures. Random coverage proves reversed bounds are
ordinary absence. Collection coverage distinguishes half-open, inclusive, and
descending ranges and exercises the `Int` minimum singleton boundary. Updated
the smoke-suite/IDE source fixtures, exhaustive `IOError` matches, public type
snapshots, tutorial, IO, concurrency, errors, VM, and standard-library guides.
Recorded Decisions #124–#125 and made the owner-requested U3 generic
parser-combinator outcome explicit in PHASE_U and THEORY.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all runtime/type/editor goldens); fmt=pass (`cargo fmt
--all -- --check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); gc-stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 50
passed and one child fixture ignored). `git diff --check` passes and no
`.snap.new` output remains. Benchmarks were intentionally not run: this audit
changes safety/API contracts but makes no new representation or speed claim;
the complete measurement remains U5 by owner policy.

Naming/guide/architecture/registry/library audit: Prelude owns the closed
`IOError` vocabulary; std modules own all new validation and scoped resource
combinators; compiler primitives and VM mechanisms remain unchanged. The
generic parser-combinator plan belongs in the explicit `std.parser` library and
must not depend on `solveig-syntax`. No Rust struct/enum, dependency, unsafe
code, duplicate algorithm, compiler-parser bridge, or transitional API was
added, so TYPE_REGISTRY and LIBRARIES are unchanged.

Next: U3 Parsing and JSON. Start with the public `std.parser` semantic/API
design following Hutton–Meijer and Parsec: result-generic parser values,
structured positioned errors, consumed-versus-empty choice, explicit attempt
and complete-input entry points, and one shared engine for text and bytes.
Implement the combinator core with a small non-JSON grammar acceptance fixture
before building JSON values, round-tripping rendering/parsing, and explicit
typed decoders on top.

### 2026-08-20 — U3.1 GENERIC PARSER LIBRARY AND PROOF GRAMMAR DONE; U3 REMAINS IN PROGRESS
Did: Added the explicit `std.parser` module with one pure combinator engine
generic over `Parser input customError value`. `InputOps input token` supplies
advancement, position tracking, checkpoint restoration, and token descriptions
without adding multi-parameter classes or type families. Structured
`ParseError` values retain deterministic expected sets, unexpected input,
grammar contexts, caller-defined errors, and structural contract failures.

Semantics: Replies distinguish empty from consumed/committed work and final
end-of-input from an incremental need for more input. Ordinary choice retries
only empty failures, `attempt` restores the initial checkpoint against the
newest supplied source, and `cut` deliberately commits. Mapping, application,
binding, fixed sequencing, labels, contexts, optionality, complete parsing,
delayed recursion, exact tokens, repetition, and allocation-avoiding folds all
share these semantics. Repetition converts a successful non-consuming parser
into a committed structural error rather than looping.

Adapters/proof: Added complete list, Unicode-text, and byte cursors plus a
persistent feedable token stream. The non-JSON configuration grammar is generic
over every `InputOps input Char`; it proves nested recursive values, custom
reserved-name errors, Functor use, labels/context, complete input, narrow
attempt, cut, consumed-choice failure, non-progress rejection, generic token
lists, bytes, and a shared prefix split across inconvenient stream chunks. The
module is shipped and embedded as an ordinary explicit std import and has no
dependency on the compiler's `solveig-syntax` parser.

Documentation: Every exposed parser type, accessor, runner, primitive,
combinator, helper, and adapter has a `-- |` API comment. Non-obvious operations
include concrete usage guidance for dynamic bind, choice/attempt, cut,
recursive grammars, custom errors, complete parsing, and stream supply. A docs
API test proves representative parser comments survive checking and are
available to hover/documentation consumers. `docs/standard-library.md` now
orients users to the generic model and directs detailed learning to method
docstrings.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all run/type/editor goldens, parser core verification,
and parser documentation extraction); fmt=pass (`cargo fmt --all -- --check`);
clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`).
`git diff --check` passes and no `.snap.new` output remains. VM GC stress was
not run because this slice changes no compiler primitive, lowering, VM, heap,
or runtime representation. Benchmarks were intentionally not run: this slice
establishes semantics and usability; U3.2 owns measured byte-scanner choices
and the complete benchmark remains U5 by owner policy.

Naming/guide/architecture/registry/library audit: `std.parser` owns the public
library abstraction; the driver only registers its shipped embedded source.
The compiler CST parser remains independent. No Rust struct/enum, dependency,
unsafe code, primitive, duplicate parsing algorithm, or transitional API was
added, so TYPE_REGISTRY and LIBRARIES are unchanged. Public type and run
snapshots were refreshed because adding an explicit std module changes their
inventories.

Next: U3.2 Efficient JSON. Define the exact future-BigInt-compatible JSON number
boundary and resource-limit API first, then implement byte parsing with UTF-8
and escape validation, deterministic `Vector`/ordered-`Map` values and
rendering, duplicate-key rejection, round trips, and direct typed decoders on
the shared parser semantics. Measure only the byte-scanning choices that decide
its representation or fast path.

### 2026-08-20 — U3.1 OPERATOR AND TYPECLASS ERGONOMICS PASS DONE
Did: Re-audited the completed parser against U1's language surface rather than
accepting named combinators as sufficient evidence. Added the documented
precedence-zero `parser <?> expectedName` operator as the std-owned infix form
of `label`. Its semantics remain precise: only empty failures receive the new
expected item, while consumed and cut failures keep their specific diagnostic.

Rewrote the configuration grammar's static structure with `<$>`, `<*>`, `<*`,
and `*>`; retained do notation for the genuinely value-dependent reserved-name
check. Added point-free definitions using sections of `<*`, `<$>`, and the
imported custom `<?>`, plus a parenthesized `(>>=)` value specialized to Parser.
This proves universal class operators, generic do desugaring, imported fixity,
custom-operator sections, higher-kinded constrained helpers, and point-free
parser construction under core verification. Runtime output and error
positions are unchanged.

Class decision: No Prelude class was added. The existing `Functor`,
`Applicative`, and `Monad` hierarchy covers all lawful universal structure.
`Alternative (Parser input customError)` cannot implement correct feedable
choice because its method would not receive the external
`InputOps input token` needed to restore checkpoints against newly supplied
chunks. Decision #127 records why `choice ops left right` remains explicit
instead of adding a class the parser cannot honestly implement.

Coverage/docs: Added extracted-doc coverage for `<?>`, refreshed the public
type snapshots, and expanded the standard-library guide with applicative,
monadic, label, and explicit-choice guidance. The complete configuration
golden remains byte-for-byte unchanged.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all run/type/editor goldens and core verification);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`). `git diff --check` passes and no `.snap.new`
output remains. VM GC stress and benchmarks were not run because this pass
changes only library source, documentation, and acceptance syntax, not runtime
machinery or a performance claim.

Next: U3.2 Efficient JSON remains the next progress item, beginning with the
exact number/resource-limit contract before measured byte scanning, values,
rendering, round trips, duplicate-key handling, and direct typed decoders.

### 2026-08-20 — U3.2 EFFICIENT JSON DONE; U3 COMPLETE
Did: Added the shipped and embedded `std.json` module over the completed
`std.parser` semantics. `Json` uses persistent `Vector` arrays and ordered
`Map String Json` objects. `JsonNumber` retains a validated RFC 8259 decimal
spelling so large and fractional inputs are never rounded through `Float` and
a future `BigInt` constructor does not change the enclosing `Json` case.
Integer, validated-string, and finite-float smart constructors are provided;
rendering revalidates directly forged number values.

Correctness/policy: Parsing consumes `Bytes`, accepts only complete input plus
JSON whitespace, validates UTF-8, all standard escapes, Unicode hex escapes and
surrogate pairs, rejects raw control bytes, rejects duplicate object names,
and implements the complete sign/integer/fraction/exponent grammar without
leading-zero acceptance. `JsonLimits` bounds total input/output bytes, nesting
depth, raw escaped string-token bytes, items per container, and number-token
bytes. Negative limits are structured errors. Deterministic rendering escapes
strings, preserves exact number text, emits object keys in ascending order,
applies the same resource policy, and round-trips the acceptance values.

Direct decoding: Added documented `Decoder` values for strings, booleans,
exact numbers, null, nullable values, homogeneous arrays, homogeneous objects,
and full `Json`, plus `Functor` mapping and a parser-composition hook. The
primitive and container decoders construct their requested values directly
rather than allocating an intermediate `Json` tree.

Performance/runtime boundary: Kept JSON policy in std and added only general
VM-backed operations: allocation-free byte span/find scans, direct UTF-8 slice
decoding, and Char/Unicode-scalar conversion. The audit also removed existing
whole-`Bytes` clones from `bytesLength`, `bytesIndex`, and `bytesSlice`; slicing
now copies only its result. Multi-object Unicode/UTF-8 result construction is
temporarily rooted across GC safe points. Decision #128 records this boundary
and TYPE_REGISTRY records that the scans borrow the existing byte payload
rather than adding a representation.

Focused measurement: `cargo bench --bench language -- json_scan` compares 500
scans of the same 256-byte digit input. Bulk scanning measured
61.543–62.003 ms (61.766 ms estimate); scalar `bytesIndex` traversal measured
140.50–155.02 ms (146.76 ms estimate), making the selected boundary 2.38×
faster by point estimate despite the shared warm compile/lower/VM startup
overhead. Only this U3.2 decision-making filter ran; the complete suite remains
reserved for U5. The workload and caveats are recorded in
`docs/benchmarks.md`.

Coverage/docs: Added the `json` golden for exact large numbers, number grammar,
Unicode and surrogate handling, invalid UTF-8, raw controls, deterministic
objects, duplicate keys, every resource bound, direct decoders, byte scanners,
render/parse round trips, and forged-number rejection. Added extracted API-doc
coverage for the number abstraction, decoder, and complete-input entry point.
Expanded the standard-library guide with bulk-byte guidance and a practical
JSON/decode walkthrough. Refreshed public type snapshots and the new authorized
run snapshot; no existing run output changed.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all run/type/editor goldens and JSON documentation);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); VM GC stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 50 passed, 1 fixture ignored).
The JSON acceptance program also passes under `SOLVEIG_GC_STRESS=1`.
`git diff --check` passes and no `.snap.new` output remains.

Naming/guide/architecture/registry/library audit: `std.json` owns JSON grammar
and public policy; `std.bytes`/`std.text` own reusable language wrappers; the
VM text builtin module owns only their representation-level operations; the
driver registers schemes and embedded source. No compiler CST parser or JSON
logic is duplicated, no Rust struct/enum, unsafe code, dependency, global
state, compatibility API, or decision-28 feature was added. LIBRARIES is
unchanged. The existing byte-string registry row was updated rather than
inventing a scanner identity.

Next: U4 HTTP and HTTPS. Begin with the public URL/method/header/request/status/
response and bounded body contracts, then make the authoritative dependency
and TLS/certificate-verification choice before implementing transport behavior.

### 2026-08-20 — U4 BOUNDED HTTP/HTTPS AND RELEASE RADAR DONE
Did: Added the shipped and embedded `std.http` module with validated HTTP/HTTPS
URLs and headers, explicit methods and optional request bodies, ordinary status
responses, case-insensitive response-header access, text conversion, and
bounded body chunk/fold helpers. Every request supplies positive response-header
and timeout bounds, a non-negative response-body bound, and an explicit bounded
redirect policy; defaults remain finite. HTTP 4xx/5xx responses stay data rather
than becoming transport errors.

Host boundary: With explicit owner approval, added ureq 3.4 with only Rustls and
platform certificate verification. A persistent agent per general blocking IO
worker reuses connections without adding an async runtime. Request parsing and
validation happen before dispatch; only fully owned host data enters workers.
The host reads at most the body bound plus one detection byte and drops the
response before the scheduler allocates the nested Solveig result. Transport,
TLS, host timeout, redirect-limit, response-header-limit, and response-body-limit
failures map to closed typed `IOError` constructors. Solveig cancellation
releases the waiting process promptly; an already-running blocking host call is
reclaimed no later than its finite request timeout. Decision #129 and the U4
TYPE_REGISTRY rows record the dependency, ownership, and cancellation boundary.

Acceptance: Added an in-process transport fixture covering content-length and
chunked framing, redirects and redirect limits, 404 response data, header/body
overflow, malformed framing, host timeouts, TLS handshake failure typing, and
prompt task cancellation. Added a pure `std.http` surface golden and extracted
API-doc coverage. Added `examples/release_radar`, which reads forty repository
identities only from `repos.txt`, dispatches them through the scoped
`std.task.mapConcurrentlyBounded` four-worker pool, restores configuration
order, decodes bounded JSON, and stores ETags in one overwritten ignored cache
file. Its deterministic local mode compares equal delayed sequential and
concurrent workloads; `--live` opts into verified HTTPS. An explicit audit
confirms no configured repository identity appears in any Solveig source.

Docs: Added `docs/http.md` and expanded the tutorial, concurrency guide,
standard-library reference, root README, and example README with limits,
status/error policy, cancellation ownership, chunk-helper honesty, HTTPS,
ETag-cache bounds, local reproducibility, and live-mode rate-limit caveats.
Public type and run snapshots were intentionally refreshed for the new module,
primitive, typed errors, and isolated library acceptance. Release Radar itself
is intentionally not an automated fixture.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all run/type/editor goldens and HTTP transport
acceptance); fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy
--workspace --all-targets -- -D warnings`); VM GC stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 50 passed, 1 fixture ignored).
`git diff --check` passes and no `.snap.new` output remains. Benchmarks were
intentionally not run: U4 makes no throughput claim, the local delay proves
overlap deterministically, and the owner reserved complete measurement for U5.

Naming/guide/architecture/registry/library audit: `std.http` owns public HTTP
policy; the VM owns only validated host transport and typed host outcomes; the
driver registers the primitive scheme and embedded module; Prelude adds only
the reusable `IOError` cases. The implementation adds one approved dependency,
no unsafe code, second scheduler, unbounded response API, global transport
state, duplicate HTTP parser, compatibility API, or decision-28 feature.
LIBRARIES is unchanged. TYPE_REGISTRY records the only new Rust structs/enums.

Next: U5 Integrated acceptance, documentation, and phase gate. Add the small
testing surface and one cross-library practical acceptance project, reconcile
the complete Phase-U tutorial/reference story, then run the reserved full
measurement and phase-exit audit without reopening the deferred formatter.

### 2026-08-20 — U4 RELEASE RADAR LIBRARY/MODULARITY AUDIT DONE
Did: Re-audited the showcase for example-local reinvention. Added documented
`std.list.length`/`isEmpty`, `std.text.length`/`isEmpty`/`lines`/`splitOnce`,
`std.time.measure`, and scoped `std.task.mapConcurrentlyBounded`. The pooled map
caps in-flight `Task` operations, retains input order through indexed ordered
collection, propagates typed worker failures, and uses nested `withThread`
scopes so success, typed failure, defect, or caller interruption cancels and
joins every worker. `std.queue.fromList` now uses the existing fold/enqueue
surface rather than retaining a second list-length implementation.

Example architecture: Replaced the 380-line monolith and bespoke channel pool
with `main`, `release_radar.client`, `release_radar.model`,
`release_radar.cache`, and `release_radar.fixture`. Main owns modes, timing, and
reporting; client owns bounded requests; model owns JSON decoding/presentation;
cache owns the persistent `Map String String` ETag index and fixed-file format;
fixture owns only the delayed loopback demonstration. Point-free composition,
operator sections, equation groups, `mapM`, `mapIO_`, persistent maps,
`bracket`, `withThread`, and the new bounded map replace application-local
plumbing. All forty identities remain opaque `repos.txt` input; a complete
per-line source audit passes.

Isolation/performance: Removed Release Radar from `golden_runner` and deleted
its expected snapshots. Automated tests never execute the application or its
live GitHub mode. Instead, hermetic collection tests cover the new list/text
surface, structured-concurrency tests cover ordered pooled success and typed
failure, and the existing dedicated loopback HTTP fixture covers transport.
Default application mode serves identical 40-request sequential and concurrent
workloads with a 40 ms response delay and fails if the concurrent elapsed time
does not win. Three strict-core manual runs measured 2509/889 ms, 2409/923 ms,
and under GC stress 2327/894 ms (sequential/concurrent): 2.60–2.82× observed
speedup. This is a reproducible showcase check, not the reserved U5 general
benchmark suite.

Docs/fixtures: Updated the standard-library reference, tutorial, concurrency
guide, HTTP guide, root README, and project README for the reusable helpers,
module ownership, measurement contract, and explicit test/network separation.
Updated the LSP broken-library fixture to copy the new legitimate `std.map`
dependency of `std.task`.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, with Release Radar absent and all hermetic helper/transport
coverage present); fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo
clippy --workspace --all-targets -- -D warnings`). Strict-core Release Radar
passes normally and with `SOLVEIG_GC_STRESS=1`; `git diff --check` passes.
No VM/runtime implementation or representation changed, so the VM crate's
separate GC-stress unit gate was not repeated. No benchmark suite ran.

Next: U5 Integrated acceptance, documentation, and phase gate remains next.
Build the small testing surface and cross-library acceptance project, reconcile
the complete Phase-U docs, then run the reserved full measurement and exit
audit without reopening the deferred formatter.

### 2026-08-21 — U5 PRACTICAL ACCEPTANCE, DOCUMENTATION, AND PHASE U GATE DONE
Did: Added the deliberately small `std.testing` surface: labeled pure
`Result` assertions, equality checks with displayed values, deterministic
first-failure collection, and failure rendering. It does not introduce a
registry, global state, discovery convention, CLI mode, or second test runner.
Added the hermetic `stdlib_practical` golden package, which composes a bounded
settings file, generic text parser, JSON object/Vector/Map decoding, one-call
high-level HTTP against its own loopback server, scoped concurrency, timeout
cancellation, typed invalid-URL handling, and the new assertions. Its direct
strict-core GC-stress run prints `stdlib practical: pass`.

Application surface: Added `std.env` fallback/required lookup and a bounded,
strict dotenv parser/loader. Blank/comment lines and optional `export` are
accepted; names are validated; duplicates and unterminated quoted values are
typed errors; there is no interpolation or shell evaluation; existing process
variables win; error descriptions never retain or print the source line.
Added `std.text.startsWith`/`stripPrefix`/`trimAscii`. Added the concise
`std.http.fetch`, `fetchWith`, `send`, `withHeaders`, `withTextBody`, and
`headersFromList` layer while preserving the explicit URL/Header/Request and
bounded transport APIs below it. HTTP status codes remain response data.

Showcase: Rebuilt Release Radar around these reusable APIs. Live mode loads the
ignored `.env`, prefers process `GITHUB_TOKEN`, disables redirects, sends the
documented GitHub headers, checks `/rate_limit` before fan-out, and distinguishes
invalid credentials, primary exhaustion/reset, secondary throttling/retry,
missing releases, malformed JSON, status, and transport failures without
printing credentials. Worker start/completion events expose actual completion
order while the final list remains configuration ordered. Successful ETags are
merged into the existing map and the one cache file is overwritten, so failed
or repeated runs neither discard prior good entries nor append indefinitely.
Repository identities remain opaque `repos.txt` input. A live authenticated
strict-core run completed forty HTTPS requests with a 5000/5000 allowance and
out-of-order completion events; a later DNS-failure run left the cache exactly
32 lines/2650 bytes. One local variable-delay comparison measured 5676 ms
sequential versus 2666 ms concurrent (2.13x observed). These are application
checks, not automated correctness fixtures or controlled optimization claims.

Test/network separation: No test references or executes Release Radar, reads
its `.env`, or contacts GitHub. Reusable dotenv behavior is covered by the
environment/filesystem golden; the new high-level fetch path is covered by the
dedicated local HTTP fixture; the integrated package uses its own loopback
service. The existing HTTP fixture also verifies that an invalid TLS peer
becomes the typed TLS error, while the explicit live application run verifies
successful platform-verified GitHub HTTPS.

Docs/snapshots: Deepened the tutorial and HTTP, concurrency, and standard
library guides for strict IO, dotenv precedence, request layers, typed status
policy, scoped concurrency/cancellation, completion order, and the testing
surface. Updated the root and example READMEs and checked in only the value-free
`.env.example`; `.env` and `.release-radar-cache` are ignored. Refreshed the
intentional std module/API snapshots and run snapshots. Shipped-source and
embedded-source registration include the same `std.testing` module.

Measurements: Ran the reserved complete Criterion suite once. VM arithmetic
had no detected change; global load stayed within the configured noise
threshold; allocation measured 8.467 ms versus 8.187 ms at Phase O with a wide
interval and severe outliers. The retained representation comparisons remain
useful after shared front-end cost: Vector/list 2.53x, Map/association-list
2.08x, Queue/append-list 1.62x, and bulk/scalar JSON scan 1.97x by point
estimate. The cold public compiler pipeline measured 222.91 ms versus 65.277
ms at Phase O (3.41x), and other language cases gained a large mostly fixed
cost. This is recorded without a runtime-regression claim: the VM kernels are
stable, while accumulated source-library checking/lowering needs profiling.
Added that work to Backlog under the existing post-R >200 ms profiling rule;
no speculative cache framework or drive-by optimization was added. Exact
intervals and caveats are in `docs/benchmarks.md`.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all run/type/editor goldens and the hermetic practical
package); fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy
--workspace --all-targets -- -D warnings`); VM GC stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 50 passed and one child fixture
ignored); strict-core practical GC stress=pass. The complete benchmark command
`cargo bench --bench vm --bench language` passed once. `git diff --check`
passes and no `.snap.new` remains.

Naming/guide/architecture/registry/library audit: std source modules own
reusable environment, text, HTTP, and testing policy; `solveig-driver` only
registers embedded source; the VM retains the existing validated host HTTP and
environment mechanisms; the example owns GitHub protocol and presentation.
No Rust type, runtime representation, primitive, dependency edge, unsafe code,
second runner, duplicate HTTP parser, or secret-bearing artifact was added.
TYPE_REGISTRY and LIBRARIES are unchanged. Decision #130 records the public
policy. Deviations: none.

Next: Phase U is complete. Resume the owner-deferred Phase T at T1: introduce
`solveig-fmt` with the approved `pretty` dependency and build documents from
the existing lossless CST, preserving trivia ownership and the S5 non-local
edit refusal. The newly recorded front-end performance backlog is important
but remains unscheduled until the owner chooses it and profiling identifies the
recomputation source.

### 2026-08-21 — U6 BOUNDED TUPLES AND COMPLETE PAIR REMOVAL DONE
Did: Added lossless CST nodes and parser/lowering support for tuple expressions,
types, patterns, and first-class tuple constructors from arity two through
eight. Unit remains `()`; one-tuples are absent; omitted fields and arities
above eight produce diagnostics. Tuple pattern elements accept full patterns
without redundant grouping, including `(Atom a, Atom b)`, and the same lowering
path serves case arms, top-level equation groups, and instance method equation
groups. Nested tuples work in every syntactic category.

Prelude/runtime: Replaced the public `Pair`/`MkPair` contract with Prelude-owned
products for arities 2–8 and tuple-spelled Eq, PartialOrd, Ord, Functor-last,
Show, Semigroup, and Monoid instances. Internal product names remain a lowering
and runtime representation detail; source-friendly types, constructor names,
exhaustiveness witnesses, and runtime display render `(a, b, …)` or `(,)`…
`(,,,,,,,)`. The VM supports the existing compact two-field object plus general
N-field products. HTTP, randomness, OS primitives, Prelude/std, examples,
fixtures, docs, and benchmark programs now use tuple syntax; no active
`Pair`/`MkPair` reference remains. `std.time.measure` is the direct
`Task (Int, a)` form, with no extra grouping required around tuple type
arguments.

IDE/acceptance: Source-signature and pretty rendering understand fully and
partially applied tuple constructors. Hovering either delimiter of an outer or
nested tuple reports that complete tuple type, while hovering an element reports
the element type. The new runtime golden covers arities 2–8, nesting,
point-free `(,,)`, top-level equations, and instance equations. Dedicated CST,
lowering, diagnostics, repository round-trip, Scry, hover, and LSP robustness
tests cover structural nodes, bounds, `(Atom a, Atom b)`, and nested delimiter
and element resolution. Decision #131 records the semantics.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 32 solveig-syntax tests, all run/type/editor goldens,
Scry, HTTP, package, and LSP retained-state stress coverage); fmt=pass (`cargo
fmt --all -- --check`); clippy=pass (`cargo clippy --workspace --all-targets --
-D warnings`); VM GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p
solveig-vm`, 50 passed and one child fixture ignored); strict-core tuple GC
stress=pass with `(3, 6, 6, 10, 15, 21, 28, 58)`. `git diff --check` passes and
no `.snap.new` remains. Benchmarks were intentionally not run: this task makes
no throughput claim and the owner requested benchmark runs only when needed.

Naming/guide/architecture/registry/library audit: `solveig-syntax` owns tuple
recognition and desugaring; `solveig-ast` owns stable Prelude identities and
source-friendly rendering; Prelude owns product definitions and lawful
instances; the VM owns heap representation and validated host-boundary tuple
decoding; `solveig-ide` extends the existing single position-resolution path.
No duplicate parser, unsafe code, dependency, global state, or new Rust stored
type was added. TYPE_REGISTRY and LIBRARIES are unchanged.

Next: Phase U is complete again. Resume owner-deferred Phase T at T1: add the
independent `solveig-fmt` crate with the approved `pretty` dependency and build
documents from the lossless CST. T1 starts with construct-by-construct formatter
goldens; T3 remains the hard round-trip/idempotence/trivia/width gate before any
CLI or LSP formatter is exposed.

### 2026-08-21 — U7 EXHAUSTIVE LOCAL PATTERN BINDERS DONE
Did: Extended every local binder position to the existing complete pattern
grammar: expression `let pattern = value in body`, do-block `let pattern =
value`, monadic `pattern <- action`, and lambda parameters. Constructor and
tuple lambda parameters are grouped with parentheses (`fun (User name email)
=> email`); `_` remains the direct ignored parameter (`fun _ => ()`). A
parenthesized annotation applies to the whole pattern, including nested tuple
and constructor patterns. Existing identifier and wildcard source remains
unchanged.

Semantics: Local patterns are exhaustive-only. Each strict let/do scrutinee and
each lambda argument is evaluated once, then matched through the existing typed
`case` and coverage machinery. Refutable constructor, list, and literal
patterns therefore report `TC0016` instead of creating a new runtime
match-failure channel; repeated variables report the existing `RES0017`.
Variable lets retain their existing direct core form, and wildcard do binds
retain `thenM`. A small lossless-CST `PatternBinder` boundary prevents a simple
name pattern from being confused with the following expression after wrapper
normalization.

IDE/docs/acceptance: Completion, semantic tokens, inlay traversal, position
facts, and local hover now recurse through nested lambda/let/do patterns and
their desugared checked cases. Focused hover coverage verifies constructor and
nested-tuple binders, body references, and tuple delimiters. The tutorial,
README limitations, and LSP guide document the syntax and exhaustive-only
policy. The new broad API corpus covers all four positions, annotations,
nested constructors/tuples, legacy forms, scope identity, repeated-variable
errors, and refutable-pattern errors. No Prelude, std, example, or existing
Solveig source was rewritten; repository source round trips and the preexisting
golden corpus remain the compatibility test. The one intentional do-layout CST
snapshot now records the structural binder node. Decision #132 records the
policy.

Suites: build=pass (`cargo build --workspace`); tests=pass twice (`cargo test
--workspace`, including runtime goldens, the new six-test pattern-binder corpus,
hover/completion coverage, and the long LSP retained-state stress suite);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`). `git diff --check` passes and no `.snap.new`
remains. VM/lowering/runtime representation did not change, so the separate VM
GC-stress gate was not required. Benchmarks were intentionally not run: the
feature makes no performance claim and the owner requested selective benchmark
runs only when needed. TYPE_REGISTRY and LIBRARIES are unchanged.

Next: U7 is complete and Phase U remains complete. The formal next planned item
is still owner-deferred T1: create the independent `solveig-fmt` crate and begin
construct-by-construct CST formatter goldens. Records remain an owner-discussed
future language feature, not an inserted plan item.

### 2026-08-21 — PUBLIC DOCUMENTATION COURSE AND EXECUTABLE EXAMPLES DONE
Did: Replaced the monolithic tutorial with a nine-chapter course under
`docs/tutorial/`, organized for a first-time language user rather than around
the repository's development phases. Rewrote the root README around installation,
one first project, a compact language tour, current CLI/editor behavior, honest
boundaries, and direct documentation paths. Removed every installation path
that required `just`; Cargo installation and the optional executable-relative
library copy are documented directly.

Practical teaching surface: Added four documentation-owned runnable packages,
separate from `examples/`: `language_tour` covers algebraic data, pattern
binders, equation-group instances, fully applied aliases, higher-rank use,
tuples, and point-free `(::)`; `file_summary` uses the ordinary `readFile` and
`writeFile` path; `concurrent_jobs` demonstrates bounded work and stable
input-order results; `local_http` combines scoped TCP handlers, typed channels,
three bounded concurrent high-level HTTP clients, and complete cleanup against
a loopback service. A dedicated integration test copies each project to a
temporary directory, runs it, checks exact output, and checks the generated
file without mutating the documentation tree or contacting the internet.

Policy/audit: Common user paths are `readFile` and `fetch`, with library-owned
HTTP defaults. `readFileLimited`, `fetchWith`, and explicit JSON/resource bounds
are taught later as opt-in trust-boundary policy, not beginner ceremony. Public
IO, HTTP, concurrency, package, error, standard-library, LSP, extension, and
showcase-application references no longer depend on phase names, golden fixture
paths, repository example apps,
roadmap prose, or an unavailable formatter. The LSP page is now an installation,
features, ownership, settings, and troubleshooting guide. Internal benchmark
and VM documents remain contributor records and are not linked as tutorial
chapters.

Verification: documentation examples=pass (`cargo test --test
tutorial_examples`, four hermetic packages); all local Markdown links resolve;
build=pass (`cargo build --workspace`); tests=pass twice (`cargo test
--workspace`, including the long runtime-golden and retained-LSP-state groups);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); `git diff --check` passes. VM/lowering/heap code
did not change, so the separate GC-stress gate was not required. Benchmarks were
not run because this task makes no performance claim and the owner requested
selective benchmark runs only when needed.

Next: This owner-requested documentation pass does not reorder the formal plan.
After its changes are committed, the next planned implementation remains the
owner-deferred Phase T, T1: introduce `solveig-fmt` and begin CST-driven
construct formatter goldens.

### 2026-08-24 — TEST HARNESS TIERING AND INTEGRATION CONSOLIDATION DONE
Did: Preserved every root integration test while replacing Cargo's 26 serial
auto-discovered integration binaries with one explicit `integration` target.
The existing files remain responsibility-oriented test modules inside that
target. Long runtime and diagnostic golden loops, LSP diagnostic conversion,
and exhaustive Scry/smoke editor token sweeps now use four deterministic
shards. The longest runtime and editor modules receive early aggregate names so
libtest overlaps them with the million-step and shorter compiler tests from the
start rather than leaving them as a serial tail. No worker pool or dependency
was added.

Test policy: Extracted the retained-LSP scenario into one shared assertion
path. The default regression performs ten successive document replacements and
retains every original diagnostic-count, workspace-count, source-map-count,
snapshot-count, and final-hover assertion. The exact 1,000-edit workload remains
as an explicitly ignored endurance test, and STARTER_PROMPT.md now requires its
separate command after changes to retained LSP state, compilation snapshots, or
incremental cache ownership. Decision #134 records the correctness/endurance
boundary and the focused-test command change.

Measurements: Runtime goldens passed in 53.61 seconds versus roughly 161
seconds sequentially. Diagnostic goldens passed in 10.43 seconds versus 34.98
seconds. LSP diagnostic conversion passed in 20.56 seconds versus more than 60
seconds. The exhaustive editor token audit passed in 27.13 seconds versus 50.22
seconds. The consolidated 121-test root target passed in 145.14 seconds in its
final isolated run. The final warm `cargo test --workspace` passed in about 3
minutes 38 seconds by command wall clock, versus about 7 minutes before target
consolidation in this session. The separate 1,000-edit endurance gate passed in
348.58 seconds; its cost was moved, not hidden.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, 121 root integration tests plus all crate/unit/doc tests);
retained-LSP stress=pass (`cargo test -p solveig-lsp
repeated_document_edits_keep_retained_lsp_state_bounded_stress -- --ignored`);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); `git diff --check`=pass; no `*.snap.new` exists.
VM GC stress=n/a because no runtime, lowering, heap, or production code changed.

Naming/guide/architecture/registry/library audit: Test infrastructure owns only
test scheduling, fixture partitioning, and stress-tier policy. No production
crate responsibility or dependency edge changed; no Rust stored type, unsafe
code, suppression, compiler/VM state, fixture, assertion, snapshot, or package
was added or removed. TYPE_REGISTRY.md and LIBRARIES.md are unchanged. The
owner's pre-existing `lib/std/src/std/task.sv` modification was preserved and
is not part of this task.

Next: Compilation/front-end reuse remains the owner-deferred performance
backlog. The formal next planned implementation is still Phase T, T1: introduce
`solveig-fmt` and begin CST-driven construct formatter goldens.

### 2026-08-24 — T1 CST DOCUMENT CONSTRUCTION DONE
Did: Added the independent `solveig-fmt` crate with the plan-approved `pretty`
0.12.5 dependency and a single public pure formatting entry point over an
existing lossless `SyntaxTree` plus its source text. The formatter walks CST
nodes rather than reconstructing grammar, builds Wadler/Lindig documents, and
uses contextual spacing, grouping, nesting, hard lines, and breakable lines.
It handles signatures with `forall` and contexts, function and application
chains, data constructors, class/instance bodies, let/if/lambda expressions,
case arms and nested patterns, do statements, mixed operator chains, parens,
lists, tuples, sections, backticks, imports, fixities, and aliases. Synthetic
layout tokens never become text. CST comment tokens remain the one emitted text
owner, multiline comments become hard-line documents, and blank-line runs at
module boundaries collapse to at most one blank line.

Tests: Added twelve construct-focused formatter snapshots. Every snapshot input
must parse, every formatted result must parse again, and formatting the reparsed
result must be byte-identical. Dedicated cases cover layout bodies, attached
constructor/method documentation comments, ordinary comments, and the combined
surface forms named by T1.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 121 root integration tests and 12 new formatter
goldens); fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy
--workspace --all-targets -- -D warnings`); `git diff --check`=pass; no
`*.snap.new` remains. VM GC stress=n/a because no runtime, lowering, heap, or
VM code changed. Benchmarks were not run because formatter construction makes
no runtime-throughput claim and the owner requested selective benchmark runs.

Naming/guide/architecture/registry/library audit: `solveig-fmt` owns only the
pure CST-to-layout-document transformation and depends in production only on
`solveig-syntax` plus `pretty`; it does not parse, resolve, typecheck, touch the
filesystem, or enter the compilation pipeline. The formatting module is above
the 400-line soft target but below the 700-line hard limit and has one cohesive
responsibility. No stored Rust struct/enum or duplicate compiler algorithm was
added, so TYPE_REGISTRY is unchanged. LIBRARIES already approves `pretty` for
Phase T; decision #135 records adoption. Deviations: none.

Next: T2 is active-plan work. Harden the already-established layout document
boundaries for nested `do`, class, and instance bodies, add explicit-layout and
comment-boundary goldens, and prove indentation normalization preserves one
source statement per output line before starting the full T3 repository and
property gate.

### 2026-08-24 — T2 LAYOUT-SENSITIVE CONSTRUCTS DONE
Did: Hardened layout document composition so a `do` expression remains on the
same line as a function equation or bind header (`main = do`, `value <- do`)
without inheriting an extra indentation level from its parent. Implicit layout
is normalized to four spaces per block. Explicit semicolons in `do`, class,
and instance bodies become hard statement boundaries, so independently parsed
statements are never reflowed onto one line. Nested statement-only `do` blocks
and leading, trailing, and inter-statement comments retain stable boundaries.

Tests: Added four focused formatter snapshots for irregularly indented nested
`do` blocks, a nested `do` used as the entire final statement, explicit
semicolon-separated `do` statements, explicit semicolon-separated class and
instance declarations, and comments around `do` statement boundaries. The
existing basic `do` snapshot now records the intended `main = do` layout.
Every focused case parses before formatting, reparses after formatting, and is
byte-idempotent on a second formatting pass.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 121 root integration tests and 16 formatter goldens);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); `git diff --check`=pass; no `*.snap.new`
remains. VM GC stress=n/a because no runtime, lowering, heap, or VM code
changed. Benchmarks were not run because layout formatting makes no runtime
performance claim and the owner requested selective benchmark runs.

Naming/guide/architecture/registry/library audit: `solveig-fmt` remains the
sole owner of pure CST-to-document layout. The formatter module is 489 lines,
above the 400-line soft target but below the 700-line hard limit, and retains
one cohesive responsibility. No stored Rust type, dependency, suppression,
unsafe code, duplicate parser, or second formatting path was added, so
TYPE_REGISTRY.md, LIBRARIES.md, and DECISIONS.md are unchanged. Deviations:
none.

Next: T3 is the formatter's hard correctness gate. Run round-trip,
idempotence, exact comment-preservation, and width checks over every Solveig
file in `examples/`, `tests/golden/run/`, `lib/prelude/`, and `lib/std/`, then
add generated-program properties with `proptest`. If `do` round-trip cannot be
made reliable, stop and report as required by the phase specification.

### 2026-08-24 — T3 FORMATTER CORRECTNESS GATE DONE
Did: Added the hard verification gate over the exact 177-file Solveig corpus
in `examples/`, `tests/golden/run/`, `lib/prelude/`, and `lib/std/`. Every file
must parse before formatting, preserve a normalized trivia-free surface AST,
preserve the exact multiset of line and block comment text, reparse without
diagnostics, format byte-identically on a second pass, and stay within the
configured 100-column width unless one indivisible token is itself wider.
Added 256 deterministic `proptest` cases generated from recursive valid
programs containing atoms, applications, operators, lambdas, lets, conditionals,
lists, tuples, explicit-semicolon `do` blocks, and cases; each generated case
runs the same complete invariant set.

Fixes found by the gate: Class and instance method continuations now retain
layout indentation; composition chains may break; deeply nested application
and let documents respect the width budget without accumulating unstable
indentation; long class/instance headers keep their bodies inside the layout
block; comments at case and layout boundaries are emitted exactly once at a
stable source-relative indentation; parenthesized layout expressions remain
part of their surrounding application; whitespace-only output lines are
empty; and nested parentheses no longer multiply visual indentation. These are
document-construction corrections only; no parser workaround or alternate
formatting path was introduced.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 121 root integration tests, 16 formatter goldens, 177
repository corpus cases, 256 generated cases, and all crate/unit/doc tests);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); `git diff --check`=pass; no `*.snap.new`
exists. VM GC stress=n/a because no runtime, lowering, heap, or VM code changed.
Benchmarks were not run because this task establishes correctness rather than a
runtime-throughput claim and the owner requested selective benchmark runs.

Naming/guide/architecture/registry/library audit: `solveig-fmt` remains the
sole owner of the pure CST-to-document transformation. Test-only surface-AST
normalization lives outside production code and covers every current surface
definition, type, pattern, statement, arm, operand, and expression variant.
The formatter module is 695 lines, below the 700-line hard limit, and remains
cohesive. No stored production Rust type, unsafe code, suppression, duplicate
parser, or second formatter was added, so TYPE_REGISTRY.md is unchanged.
`proptest` 1.11.0 is an approved test-only dependency; decision #136 records
its adoption. Deviations: none.

Next: T4 adds the user-facing `solveig fmt [--check] [--stdin] [paths...]`
command. It must use this single formatter path, report parse errors without
changing the affected source, and preserve the package read-only boundary.

### 2026-08-24 — T4 FORMATTER CLI DONE
Did: Added `solveig fmt [--check] [--stdin] [--width N] [paths...]` to the
root CLI. With no paths it formats every module in the nearest local package;
explicit files and directories are canonicalized, deduplicated, and processed
in deterministic path order; standalone source files work without a manifest.
`--stdin` parses and formats one source without loading a project, while
`--check` prints deterministic unified-style diffs, writes nothing, and exits
non-zero exactly when formatting would change source. Width is the phase's sole
option and defaults to 100.

Safety: File mode loads the project and calls the existing
`CompilationIdeExt::ensure_source_editable` authority for every selected path.
Dependency, implicit, and unknown sources are rejected rather than classified
again in the CLI. Every selected file is permission-checked, read, parsed, and
formatted before the first write, so one parse failure leaves the complete
selection untouched. Parser diagnostics use the existing terminal renderer.
Formatting continues to delegate to the sole `solveig-fmt` CST transformation.

Tests: Added six CLI acceptance tests covering stdin without a project,
explicit standalone files, clean and dirty `--check` behavior, default
whole-local-package formatting, multi-file parse-error atomicity, and path
dependency refusal. The dependency case uses a non-canonical `../` path to
prove canonicalization occurs before the shared package-kind query.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 127 root integration tests, 16 formatter goldens, 177
repository corpus cases, 256 generated cases, and all crate/unit/doc tests);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); `git diff --check`=pass; no `*.snap.new`
exists. VM GC stress=n/a because no runtime, lowering, heap, or VM code changed.
Benchmarks were not run because CLI orchestration makes no runtime-throughput
claim and the owner requested selective benchmark runs.

Naming/guide/architecture/registry/library audit: The root `solveig` package
owns CLI argument parsing, source selection, terminal output, and application
of explicitly requested file edits; `solveig-fmt` remains pure and independent.
The command calls the existing IDE edit authority instead of introducing a
second package policy. The new CLI module is 298 lines, below the 400-line soft
target, and every new function name is unique across `src/` and `crates/`.
No stored Rust type, external package, unsafe code, suppression, formatter, or
parser implementation was added, so TYPE_REGISTRY.md and LIBRARIES.md are
unchanged. Decision #137 records the root package's existing-crate dependency
edges and validation-before-write behavior. Deviations: none.

Next: T5 wires `textDocument/formatting` and
`textDocument/rangeFormatting` through `solveig-ide` and the LSP adapter.
Whole-document formatting delegates to this same formatter; range formatting
must select the smallest enclosing top-level definition and must refuse
non-local sources through the same editability query.

### 2026-08-24 — T5 LSP FORMATTER WIRING DONE
Did: Added protocol-agnostic whole-document and range-formatting queries to
`solveig-ide`, backed by retained lossless CSTs and returning the existing
`SourceTextEdit` type. `solveig-lsp` now advertises and implements
`textDocument/formatting` and `textDocument/rangeFormatting`; both operate on
the checked open-buffer overlay rather than rereading disk. The LSP adapter
converts only positions and text edits. Line width defaults to 100 and the one
custom formatting property is `lineWidth`; absent, invalid, and zero values
use the default. `onTypeFormatting` remains unadvertised and unimplemented.

Range semantics: `PositionIndex` retains the parsed module's top-level CST ids.
A nonempty request formats the definition it intersects only when exactly one
top-level definition is touched; a cursor request must be inside one. Requests
that touch two definitions or only inter-definition trivia return no edits.
`solveig-fmt::format_subtree` renders that exact CST node without a synthetic
file-final newline and returns the concrete source range owned by the subtree,
so replacement and trivia ownership stay aligned. Whole-document formatting
continues to call the same `solveig_fmt::format` entry point as the CLI.

Safety: Both IDE queries call the existing `ensure_source_editable` package
authority before any formatting work. Dependency and implicit-library requests
therefore produce the same structured errors as rename. A retained CST with a
parser error produces no edit, a clean document produces an empty edit list,
and ranges crossing structural boundaries cannot be partially reformatted.

Tests: Added a focused formatter subtree test; IDE tests for full-document,
single-definition, cross-definition, parser-error, dependency, and implicit
source behavior; an end-to-end LSP test using an unsaved overlay; and line-width
option/default coverage. Server capability coverage now requires both
formatting providers.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 129 root integration tests, 17 formatter unit goldens,
177 repository corpus cases, 256 generated cases, 35 default LSP tests with the
1,000-edit endurance tier ignored as designed, and all crate/unit/doc tests);
fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); `git diff --check`=pass; no `*.snap.new`
exists. VM GC stress=n/a because no runtime, lowering, heap, or VM code changed.
The retained-LSP endurance gate is n/a because request handlers and derived IDE
position facts changed, not LSP state, compilation snapshots, or cache
ownership. Benchmarks were not run because protocol wiring makes no runtime
throughput claim and the owner requested selective benchmark runs.

Naming/guide/architecture/registry/library audit: `solveig-fmt` remains the
sole source renderer; `solveig-ide` owns structural selection, package policy,
and protocol-neutral edits; `solveig-lsp` remains a DTO adapter. ARCHITECTURE.md
now records the formatter layer and its permitted downward dependency from the
IDE. The formatter document module is exactly 700 production lines and the new
IDE formatting module is 84 lines. No new stored Rust type, third-party
library, unsafe code, lint suppression, parser, formatter, or edit payload was
added, so TYPE_REGISTRY.md and LIBRARIES.md are unchanged. Decision #138
records the dependency and structural-range policy. Deviations: none.

Next: T6 verifies VS Code format-on-save, adds `Solveig: Format Document`, and
writes `docs/formatting.md` covering the canonical style, `lineWidth`, CLI/CI
usage, editor setup, range behavior, read-only package behavior, and the
round-trip safety guarantee.

### 2026-08-24 — T6 VS CODE INTEGRATION AND FORMATTING GUIDE DONE
Did: Completed the VS Code formatter integration without adding a second
formatter or save hook. The extension contributes `Solveig: Format Document`,
which invokes VS Code's standard document-formatting action, and exposes the
single `solveig.formatting.lineWidth` setting with a default of 100. The value
travels in LSP initialization options because VS Code's ordinary formatting
request supplies only its standard editor options; changing the setting
restarts the server. A positive request-local `lineWidth` property remains the
higher-priority path for other LSP clients.

Verification and packaging: Added a dependency-free Node test that activates
the extension against stubbed VS Code and language-client APIs, verifies the
manifest, standard file and untitled selectors, initialization width, absence
of formatter middleware, command routing, and the non-Solveig guard. Added
repository metadata required by `vsce` to resolve the extension README's
relative documentation links, and excluded tests from the VSIX. `npm run
check` passes and `npm run package -- --out /tmp/solveig-t6.vsix` produces a
458.39 KB package. Packaging retains advisory warnings about the extension's
missing packaged LICENSE and unbundled JavaScript; neither affects correctness
and bundling is not part of T6.

Documentation: Added `docs/formatting.md` with the canonical four-space style,
the sole width option, CLI paths/stdin/write safety, CI check mode, editor and
format-on-save setup, structural range behavior, other-client initialization,
read-only package ownership, troubleshooting, and the round-trip/idempotence
guarantees. Updated the root README, tutorial tooling chapter, language-server
guide, and extension README so no current user-facing page claims formatting
is unavailable.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 129 root integration tests, 17 formatter unit goldens,
the 177-file corpus, 256 generated formatter cases, and 35 default LSP tests
with the endurance tier ignored as designed); fmt=pass (`cargo fmt --all --
--check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); focused LSP width and initialization tests=pass; extension
check/package=pass; `git diff --check`=pass; no `*.snap.new` exists. The
separate retained-state endurance gate passes 1,000 edits in 348.22 seconds.
VM GC stress=n/a because no runtime, lowering, heap, or VM code changed.
Benchmarks were not run because editor integration makes no runtime-throughput
claim and the owner requested selective benchmark runs.

Naming/guide/architecture/registry/library audit: `solveig-fmt` remains the
sole CST-to-text implementation; `solveig-lsp` owns protocol and client
configuration conversion; the extension only configures and invokes VS Code's
standard LSP feature. `server.rs` is 670 production lines and the extracted
configuration module is 53 lines, both within the guide limit; `extension.js`
is 361 lines. No new compiler/VM concept type, external package, unsafe code,
lint suppression, formatter path, parser path, position resolver, or cache was
added, so TYPE_REGISTRY.md and LIBRARIES.md are unchanged. Decision #139
records width routing and standard editor-command/save behavior. Deviations:
none.

Next: Phase T and every currently active planned phase are complete. There is
no unchecked active task in this plan. The next implementation requires owner
selection: reactivate the deferred Phase N REPL at N1, or promote one specific
Backlog item; the compiler/front-end performance profile is the most directly
motivated Backlog candidate from the existing records.

### 2026-08-24 — T6 FORMATTER LAYOUT QUALITY FOLLOW-UP DONE
Did: Surveyed canonical output from the concurrent downloader, Release Radar,
`std.json`, `std.task`, and the Prelude instances after the owner reported
layout defects. Import declarations now form one compact block followed by
exactly one blank line before the first declaration or its leading comment;
same-line import comments remain attached to their import. Recursive function
types no longer accumulate indentation at every arrow, so every broken
continuation starts at the same four-space column. Long predicate contexts
benefit from the same non-cumulative type-chain policy.

Delimiter and expression quality: Broken tuples and lists now place their
contents one level inside balanced opening and closing delimiters. Ordinary
parenthesized applications remain compact, while parenthesized multiline
lambdas and layout expressions put the closer on an aligned line instead of
leaving runs of closing parentheses at the end of a deeply nested body. A
broken `let` now aligns `in` with `let` rather than nesting it under the
initializer. These are document-construction changes only; source structure,
comments, and the parser are unchanged.

Tests: Added focused coverage for the reported `runPool`-shaped signature,
nested tuple/list/group delimiters, an import block followed by declaration
documentation, and a same-line trailing import comment. Refreshed only the
three existing snapshots whose canonical import, let, or delimiter layout
changed. The formatter's complete hard gate passes all 21 focused cases, the
177-file repository corpus, and 256 generated valid programs with round-trip,
comment, idempotence, and width checks.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 129 root integration tests, the formatter hard gate,
35 default LSP tests with the endurance tier ignored as designed, and every
crate/doc test); fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo
clippy --workspace --all-targets -- -D warnings`); `git diff --check`=pass; no
`*.snap.new` exists. VM GC stress=n/a because no runtime, lowering, heap, or VM
code changed. LSP endurance=n/a because no retained editor state, snapshot, or
cache ownership changed. Benchmarks were not run because layout quality makes
no runtime-throughput claim and the owner requested selective benchmark runs.

Naming/guide/architecture/registry/library audit: `solveig-fmt` remains the
single pure CST-to-document implementation. Structural composition stays in
`document.rs` (513 lines); token emission, CST boundaries, and canonical
separators moved to the cohesive `document/tokens.rs` module (387 lines), so
both remain below the 700-line hard limit. Every new function name is unique
across `crates/`. No stored type, external package, unsafe code, suppression,
parser, formatter path, or position resolver was added, so TYPE_REGISTRY.md,
LIBRARIES.md, and DECISIONS.md are unchanged. The owner's already-formatted
concurrent-downloader and Release Radar files were preserved as separate
working-tree changes rather than rewritten or reverted. Deviations: none.

Next: The active plan remains complete. The recommended next promoted Backlog
task is still profiling compiler/front-end time in implicit-library checking,
whole-program merge/lowering, and cache invalidation; the alternative is owner
reactivation of deferred Phase N at N1.

### 2026-08-24 — PHASE V CONTRACT AND V1 START
Did: Added Phase V as four outcome tasks and marked V1 active. Wrote
`PHASE_V_MODULES_STDLIB.md` as the complete end-to-end contract for centralized
package-internal/module-private/external visibility; qualified-by-default
imports; explicit unqualified selections, renames, and re-exports; opaque/open
data APIs; indivisible classes; graph-wide coherent instances; total strict
Prelude foundations; typed domain errors and strong domain values; one
higher-rank scoped stream protocol; packed text/bytes and builders; persistent
ordered and hash collections; practical filesystem/process/concurrency/testing/
parser/JSON/HTTP/network APIs; and the complete migration and proof gates.

Plan integration: Locked the module and strict-library contracts as overview
decisions 36–37 and append-only decisions #140–#141. ARCHITECTURE.md now assigns
syntax to `solveig-syntax`, visibility/coherence to `solveig-resolve`, package
identity to `solveig-package`, retained visibility facts to `solveig-ide`, host
mechanisms to `solveig-vm`, and high-level policy to Prelude/std. THEORY.md now
records the Haskell/Rust module references, rank-2 parametricity basis, HAMT,
Unicode, HTTP/TLS/URL standards, and property-testing references.

Safety: No parser keyword was added before resolver enforcement exists. That
avoids a source form that appears accepted while still leaking every binding.
The implementation must retain complete local APIs separately from external
projections so sibling modules and IDE facts are not destructively filtered.
No compiler, runtime, library source, test fixture, dependency, or public API
changed in this planning slice.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 129 root integration tests, 21 formatter unit cases,
the complete formatter corpus/generation gates, 35 default LSP tests with the
endurance tier ignored as designed, and all crate/unit/doc tests); fmt=pass
(`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); `git diff --check`=pass. VM GC stress=n/a
because no runtime, lowering, heap, or VM code changed. Benchmarks were not run
because no representation or performance claim changed.

Naming/guide/architecture/registry/library audit: This slice changes only
ignored planning sources. It adds no Rust item, duplicate implementation,
dependency edge, suppression, unsafe code, or stored production type, so
TYPE_REGISTRY.md and LIBRARIES.md are unchanged. The Phase-V specification is
the authority for the active V1 implementation. Deviations: none.

Next: Implement V1 as one gated migration. First add the final directive/entity
surface and complete/local/external API representation together, then enforce
import/re-export opacity and ambiguity, build order-independent graph-wide
instance coherence, migrate every source and tool, and only then expose the new
syntax as complete.

### 2026-08-24 — V1 RETAINED MODULE-DIRECTIVE MODEL STARTED
Did: Added the final surface-AST representation needed by V1 without accepting
partially enforced source syntax. `ParsedModule` now retains `ModuleDirectives`;
entity selections distinguish explicit all from precise lists, opaque data from
open constructors, exact source spans, and optional local renames; re-exports
retain their source module and CST/span identity. Existing source lowers to an
explicit empty directive set through both ordinary and lexer-error paths.

Tests: Added a focused lowering regression proving modules without V1 syntax
retain absent external exports and empty private/re-export lists. The complete
workspace suite remains byte-identical; no snapshot changed.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 129 root integration tests, 33 syntax tests, formatter
corpus/generation gates, 35 default LSP tests with the endurance tier ignored as
designed, and every crate/unit/doc test); fmt=pass (`cargo fmt --all --
--check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); `git diff --check`=pass. VM GC stress=n/a because no runtime,
lowering IR, heap, or VM code changed. Benchmarks were not run because this
retained syntax data makes no performance claim.

Naming/guide/architecture/registry/library audit: `solveig-syntax` owns the
surface representation and lowering initialization, matching its one-sentence
responsibility. No parser keyword, resolver policy, second algorithm,
dependency, unsafe code, suppression, or compatibility mode was introduced.
TYPE_REGISTRY.md records the new surface concepts; LIBRARIES.md is unchanged.
All production modules remain below their size limits. Deviations: none.

Next: Parse and lower `export`, `private`, and `reexport` into this model while
adding complete/package/external API projections in `solveig-resolve` in the
same gated slice. The compiler must not accept those keywords until their
visibility is enforced.

### 2026-08-24 — V1 CENTRALIZED VISIBILITY AND RE-EXPORT CAPABILITY DONE
Did: Completed the first V1 capability as an end-to-end source migration rather
than a syntax-only increment. `export`, `private`, and `reexport` now parse and
lower through the lossless CST into precise entity selections with ordinary and
operator renames, opaque or fully open data exposure, and exact directive spans.
The resolver retains complete, external, defining-module-private, and
re-export-provenance API projections. Same-package imports can use unlisted
package-internal names, dependency packages see only explicit exports, private
names stay confined to their defining module, classes remain indivisible, and
re-exports preserve stable definition identities, fixities, documentation,
constructor exposure, and typed information across chains. Re-exporting does
not introduce an unqualified name inside the facade; a local use needs an
explicit import, exactly as the Phase-V contract requires. Re-export edges now
participate in deterministic module ordering and cycle detection, and failed
dependencies propagate through checking.

Tools and migration: Formatter output treats directives, re-exports, and
imports as one canonical header block with a blank line before declarations.
Completion, keyword classification, semantic tokens, TextMate grammar, hover,
definition navigation, references, and code-action API construction consume the
same retained directive/resolution facts. Every shipped Prelude and std module
now has a deliberate external export list; internal helpers and opaque
representations no longer leak accidentally. The embedded-library module table
now includes the already-shipped map, queue, set, and vector modules. README,
the package reference, tutorial package chapter, and diagnostic reference
describe only the enforced behavior, including facade-local import rules.

Tests: Added syntax/lowering cases for absent, multiline, renamed, operator,
opaque/open, and compiler-primitive directive forms; resolver cases for the
three visibility views and re-export projections; formatter header coverage;
and hermetic package projects proving typed renamed terms/operators, open
constructors, facade-local non-import, same-package privacy, and cross-package
opaque/internal/private refusal. The final root integration suite has 132
passing tests. The one source-location expectation shifted by the new Prelude
header and was updated to the verified definition line; no snapshot was
refreshed and no `*.snap.new` exists.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 132 root integration tests, 22 formatter unit cases,
the 177-file repository corpus, 256 generated formatter programs, 35 default
LSP tests with the stress tier ignored as designed, and every crate/unit/doc
test); fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy
--workspace --all-targets -- -D warnings`); `git diff --check`=pass. The
required retained-state gate passes 1,000 LSP edits in 352.91 seconds. VM GC
stress=n/a because no runtime, lowering IR, heap, or VM implementation changed.
Benchmarks were not run because this is a semantic/editor capability and the
owner requested selective benchmark runs.

Naming/guide/architecture/registry/library audit: Syntax representation stays
in `solveig-syntax`, visibility and API composition in `solveig-resolve`, and
driver code only orchestrates dependency-first projections. Newly added
visibility and import orchestration were split into cohesive included modules;
all touched production modules are at or below the 700-line hard limit
(`api_build.rs` 695, `module_api.rs` 672, `frontend.rs` 591). Every new function
name has one definition. TYPE_REGISTRY.md records CST-backed module entities,
`ApiNames`, and the untyped/typed projection invariants. No dependency, unsafe
code, lint suppression, second parser, formatter path, position resolver, or
cache was added, so LIBRARIES.md and DECISIONS.md need no entry. Deviations:
none.

Next: V1 remains active. Complete the final import surface end to end:
qualified-by-default `import M`, aliases, exact/open/`*` unqualified selections,
renames, ambiguity diagnostics, fixity/IDE behavior, and the complete source
migration. Then finish V1 with graph-wide order-independent coherent instances,
orphan/overlap proof projects, and the final V1 acceptance audit.

### 2026-08-25 — V1 FINAL ENTITY-AWARE IMPORT CAPABILITY DONE
Did: Completed the final import model end to end. Bare `import M` is now
qualified-only; `import M as Alias` replaces the default qualifier; precise
lists add exactly their selected or renamed unqualified entities while retaining
the full qualified API; and `import M(*)` is the sole explicit open-all form.
The shared resolver projection handles ordinary names and operators, fixities,
documentation, aliases, opaque/open data, type renames, constructor ownership,
and indivisible classes. Direct constructor or method selection is rejected in
favor of `T(..)` or its owning class. Independent bad selections aggregate,
same-definition imports deduplicate, different definitions are ambiguous, and
colliding short module qualifiers have the new deterministic RES0020 diagnostic.
Implicit Prelude exposure uses the same API machinery without reserving its
short module segments, while canonical `prelude.*` qualification remains valid.

Tools and migration: Parser/lowering retain the complete selection, alias,
entity, rename, CST, and span facts, including qualified constructors in
patterns. Formatter, completion, hover, definition, references, code actions,
semantic tokens, and LSP protocol tests consume those retained facts. The
formatter now preserves the required space in operator renames such as
`(+++) as (<+>)`. Every shipped Prelude/std source, example, tutorial project,
fixture, embedded test source, and snapshot that depended on the former bare
open import was migrated to explicit `(*)`; direct constructor selections use
their owning open data type. README and the package/diagnostic references now
document qualification, aliases, exact selections, entity closure, renames,
ambiguity, the absence of `hiding`, and implicit Prelude behavior.

Tests: Added syntax/lowering coverage for all retained import forms; resolver
and project proofs for qualified-only imports, exact values/types/operators/
classes, qualified constructors in patterns, alias suppression, open-all,
renames, constructor/method ownership diagnostics, aggregated errors,
same-identity deduplication, ambiguity, and qualifier collisions; formatter
coverage for bare/star/open/renamed/operator imports; and project completion
coverage proving selected unqualified names, complete qualified APIs, and alias
suppression. Updated only snapshots whose source migration or exact semantic
token/line coordinates changed; no pending `*.snap.new` remains.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 139 root integration tests, 22 formatter unit cases,
the repository corpus/generated formatter gates, 35 default LSP tests with the
stress tier ignored as designed, and every crate/unit/doc test); fmt=pass
(`cargo fmt --check`); clippy=pass (`cargo clippy --workspace --all-targets --
-D warnings`); `git diff --check`=pass. The required retained-state gate passes
1,000 LSP edits in 355.86 seconds. VM GC stress=n/a because no lowering IR,
heap, VM, or runtime implementation changed. Benchmarks were not run because
this is a source-semantics/editor capability and the owner requested benchmark
runs only when needed.

Naming/guide/architecture/registry/library audit: `solveig-syntax` owns the
retained surface facts, `solveig-resolve` owns the single entity projection and
name policy, the driver only orchestrates complete and unqualified API views,
and IDE/formatter layers consume those facts without reconstructing import
semantics. The new projection lives in a cohesive 200-line module;
`api_build.rs` is 551 lines and the import/typed API records are documented in
TYPE_REGISTRY.md. No dependency, unsafe code, suppression, cache, alternate
parser, formatter, position resolver, or duplicate selection algorithm was
added, so LIBRARIES.md and DECISIONS.md need no entry. Deviations: none.

Next: V1 remains active. Build the graph-wide, order-independent coherent
instance environment before constrained-term checking; enforce class-or-
outermost-type package ownership after alias expansion; diagnose every orphan,
duplicate, and overlap independent of imports and module order; add the
instance-only/orphan/overlap proof projects; then run the final V1 acceptance
audit.

### 2026-08-25 — V1 GRAPH COHERENCE AND PHASE ACCEPTANCE DONE
Did: Completed the remaining V1 instance semantics and the final phase audit.
The frontend now resolves every module in the loaded package graph, invokes one
resolver-owned coherence pass, and only then checks constrained terms against
one fixed graph-wide instance environment. Instances are no longer transported
through imports or typed display projections. The checker retains directional
instance matching and evidence construction but no longer owns orphan or
overlap policy. `RES0021` rejects an instance whose package owns neither its
class nor its alias-expanded outer type constructor; `RES0022` reports both
precise definitions for structurally overlapping heads. Both are hard errors
before use-site checking, including unused instances.

Incremental and retained state: Instance IDs remain graph-unique across reused
and newly resolved modules. `PackageCache` retains current instance-contributor
membership, and normal reverse-dependency invalidation expands to the complete
graph whenever it reaches a current or former contributor. Global supporting
kind, class, alias, and identity facts are available during staged resolution
and checking without entering name lookup or simulating synthetic imports.
Cached typed re-exports and aliases therefore remain valid in the two-stage
frontend, while ordinary unrelated edits retain their existing narrow reuse.

Tests and migration: Added hermetic package proofs that a consumer sees an
instance-only module it never imports with either early or late filename order;
alias-expanded orphans fail with the instance module on either side of module
order; general/specific cross-module overlaps fail once in both orders even
when unused; and changing an instance module invalidates and rechecks an
otherwise unrelated consumer. The former unimported-instance failure fixture
is now a successful package project. The former orphan warning fixture moved to
the resolver diagnostic suite, and the overlap snapshot now records RES0022's
primary and secondary spans. These snapshot changes are the V1-authorized
semantic migration; no pending `*.snap.new` remains.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 143 root integration tests, all four runtime-golden
shards, loopback HTTP, 22 formatter unit cases, repository/generated formatter
verification, 35 default LSP tests with the stress tier ignored as designed,
and every crate/unit/doc test); fmt=pass (`cargo fmt --all -- --check`);
clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`); `git diff
--check`=pass. The required retained-state gate passes 1,000 LSP edits in
388.75 seconds. VM GC stress=n/a: production runtime, lowering IR, heap, and VM
semantics did not change; the sole `solveig-lower` edit removes an obsolete
field from a unit-test fixture. Benchmarks were not run because V1 is a source
semantics/compiler capability and the owner requested benchmark runs only when
needed.

Naming/guide/architecture/registry/library audit: `solveig-resolve` owns the
single graph coherence algorithm and diagnostics; the driver only orchestrates
resolve, validate, and check stages; the checker owns type-directed selection
and evidence. The existing structural overlap unifier remains the sole overlap
algorithm. The expanded frontend was split into a cohesive instance staging
fragment and remains below the 700-line hard limit at 660 lines; the new
resolver coherence module is 101 lines. Every new function name has one
definition. Pre-existing oversized modules touched here only lost obsolete
policy or one fixture field. TYPE_REGISTRY.md records alias-expanded ownership
and whole-graph cache invalidation. DECISIONS.md #142 records staging and cache
semantics. No dependency, unsafe code, lint suppression, synthetic import,
parallel coherence implementation, or second cache was added; LIBRARIES.md is
unchanged. Deviations: none.

Next: Start V2. Complete the total strict foundation as one coherent public
contract: typed/displayable errors, the final core typeclasses and laws,
stack-safe finite List, packed Text/Bytes and builders, Path and Duration,
scoped Stream, and the full persistent collection family.

### 2026-08-25 — V2 ORDER-FLEXIBLE MODULE HEADER ENTRY CORRECTION DONE
Did: Completed the owner-added V2 entry correction without changing module
semantics. The parser now accepts `import`, `export`, `private`, and `reexport`
in any order in the initial header, including imports-first and alternating
groups. The first ordinary declaration closes that region; every later header
item receives one precise PAR0001 diagnostic explaining the boundary and is
excluded from the lowered module API. Existing directive-first source remains
valid.

CST, lowering, and formatting: Kept the existing compact CST vocabulary and
group nodes, so legacy source retains its prior CST shape and no snapshot moved.
Replaced the lowering layer's separate first-list/direct-node fallback paths
with one ordered header-item walk that accepts compact single items and grouped
items, then aggregates the unchanged `ModuleDirectives` and import ASTs. The
formatter already renders CST order; focused coverage now proves that it keeps
alternating items, leading/trailing comments, and the chosen order while
leaving one blank line before definitions. README, the package reference, and
the package tutorial now document and demonstrate imports-first layout.

Tests: Added parser proofs for lossless alternating order and the precise late-
item error; lowering proofs that every alternating group enters one module API
and late items do not; exact formatter/comment/idempotence coverage; and a
hermetic compiled package whose exporting module alternates imports, `export`,
and `private`. Existing CST goldens and every snapshot remain byte-identical;
no `*.snap.new` exists.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 144 root integration tests, 41 syntax tests, 23
formatter unit tests, repository/generated formatter verification, all four
runtime-golden shards, loopback HTTP, 35 default LSP tests with the stress tier
ignored as designed, and every crate/unit/doc test); fmt=pass (`cargo fmt --all
-- --check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); `git diff --check`=pass. VM GC stress=n/a because no lowering IR,
heap, VM, or runtime implementation changed. The 1,000-edit retained-state gate
is n/a because no compiler cache, compilation snapshot, or retained LSP state
changed. Benchmarks were not run because this is parser/formatter ergonomics and
the owner requested benchmark runs only when needed.

Naming/guide/architecture/registry/library audit: `solveig-syntax` owns the
single header grammar and CST-to-surface aggregation; `solveig-fmt` continues
to consume the retained CST without reconstructing semantics. The two new
production functions each have one definition. `parser/module.rs` is 208 lines,
`lowering/module.rs` fell from 355 to 320 lines by deleting duplicate fallback
logic, and formatter production code did not change. DECISIONS.md #143 records
the owner-approved placement contract. No retained type, dependency, unsafe
code, lint suppression, second parser, reordered formatter path, or resolver
policy was added, so TYPE_REGISTRY.md and LIBRARIES.md are unchanged.
Deviations: none.

Next: V2 remains active. Begin the total-foundation migration with the public
Prelude algebra and error contract: retain Haskell-style `Show`, migrate the
duplicate `Result` vocabulary to `Either`, add only lawful
`Foldable`/`Traversable`/`Hashable`, make canonical partial
operations total, and establish the typed host/domain error vocabulary that the
remaining V2 data and stream APIs will share.

### 2026-08-25 — V2 HASKELL-STYLE FAILURE VOCABULARY DONE
Did: Corrected the V2 public contract before adding more algebra. Removed the
duplicate language-level `Result e a = Ok a | Err e` type and all of its class
instances. `Either e a`, with `Left` for expected failure and `Right` for
success, is now the sole fail-fast pure error value. Migrated std bytes, env,
HTTP, JSON, and testing APIs; the concurrent downloader; hermetic fixtures;
runtime goldens; tutorial code; API references; and generated type surfaces.
Kept `Show` as the sole rendering class and rejected the planned `Display`
duplicate. Decision #144 records the owner-approved Haskell naming policy and
the phase specification now calls the future hashing class `Hashable`.

Compiler/runtime boundary: UTF-8 decoding is a primitive whose inferred type
and allocated constructors had named `Result`, so the compiler now constructs
`Either IOError String` and the VM resolves `PreludeEitherLeft` and
`PreludeEitherRight` roles. The roles refer to the ordinary Prelude
constructors rather than maintaining a hidden compatibility sum. Focused VM
tests prove both valid and invalid UTF-8 allocations across GC safe points, and
the compiled invalid-byte file/handle regression proves the end-to-end type and
constructor contract. Rust's implementation-level `Result` remains unrelated.

Tests and snapshots: All four runtime-golden shards pass after the source
migration. Refreshed only the two generated checker API/type snapshots, whose
semantic differences are the intended `Result` to `Either` type changes; no
pending `*.snap.new` remains. The documentation project suite compiles and
runs all tutorial examples.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 144 root integration tests, all runtime and diagnostic
shards, 23 formatter unit tests plus both corpus verification tests, 35 default
LSP tests with its stress tier ignored as designed, 41 syntax tests, 50 VM
tests, and every crate/unit/doc test); VM GC stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 50 pass and the child fixture
ignored as designed); fmt=pass (`cargo fmt --all -- --check`); clippy=pass
(`cargo clippy --workspace --all-targets -- -D warnings`); `git diff
--check`=pass. The 1,000-edit retained-state gate is n/a because no cache,
incremental invalidation rule, compiler snapshot representation, or retained
LSP state changed. Benchmarks were not run because this is a naming and public
sum-type consolidation with no algorithm or representation change.

Naming/guide/architecture/registry/library audit: Prelude owns the one
language-level failure sum and its lawful instances; the driver owns the
builtin type scheme; the VM only allocates the resolved constructor roles.
There is one UTF-8 decoding path and no compatibility alias or parallel
abstraction. The pre-existing oversized `ast/tables.rs` and
`compile/builtins.rs` files changed by six and four lines respectively and gain
no responsibility or length. No retained Rust type, dependency, unsafe code,
lint suppression, global state, or library choice changed, so TYPE_REGISTRY.md
and LIBRARIES.md are unchanged. Deviations: none.

Next: V2 remains active. Complete the Haskell-style Prelude algebra slice:
introduce lawful `Foldable`, `Traversable`, and `Hashable` contracts, retain one
strict stack-safe `foldl`, give only useful coherent instances, and add
executable class-law and equality/hash-coherence coverage. The typed host and
domain error migration follows on that stable algebra.

### 2026-08-25 — V2 STRICT PRELUDE ALGEBRA DONE
Did: Completed the V2 algebra slice with the Haskell-style names approved by
the owner. Added `Foldable` with strict `foldl` and `foldr`, `Traversable` with
`traverse` and `sequenceA`, and `Hashable` with `hashWithSalt` and `hash`.
`Traversable` has the explicit `Functor` and `Foldable` superclasses. Existing
List-facing `foldl`/`foldr` uses remain source-compatible through the class
methods; `mapM` and `sequence` now delegate to the canonical traversal
abstraction instead of maintaining a parallel implementation.

Instances and strict behavior: Added lawful instances for `Maybe`, strict
`List`, `Either` in its right parameter, and tuple constructors of every
supported arity from two through eight in their final parameter. List's left
fold is tail-recursive; its right fold uses a stack-safe reverse/left-fold
implementation; and traversal builds through a stack-safe left fold before
restoring order. Effects are deterministic and sequential from left to right,
including `IO`; no class operation hides concurrency. Added structural
`Hashable` instances for exact primitives and the same algebraic structures.
`Hashable` requires `Eq`; equal values hash equally; exact outputs are neither a
serialization format nor cryptographic. Float deliberately has no instance.

Proof corpus and documentation: Added a hermetic runtime project covering fold
direction and non-commutative `foldMap`; traversal identity, composition, and
naturality; failure propagation; `Maybe`, `Either`, and every tuple arity;
hash determinism, salting, structural coherence, and every tuple arity; 20,000
element stack-safety for both folds and traversal; and observable left-to-right
IO visitation. The project passes `--verify-core` under VM GC stress. Updated
the Prelude reference, standard-library guide, abstraction tutorial, language
basics, API type goldens, hover expectation, and formatter repository corpus.
No live network or benchmark is part of the proof.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test --workspace`, including 144 root integration
tests, all runtime-golden shards, 23 formatter unit tests plus both corpus
verification tests, 35 default LSP tests with its explicit retained-state stress
tier ignored as designed, 41 syntax tests, 50 VM tests, and every crate/unit/doc
test). The focused algebra project also passes `SOLVEIG_GC_STRESS=1 cargo run --
--verify-core --project-root tests/golden/run/prelude_algebra`. VM GC
stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 50 pass and the
child fixture ignored as designed); fmt=pass (`cargo fmt --all -- --check`);
clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`); final
`git diff --check`=pass. The 1,000-edit retained-state gate is n/a because no compiler
cache, invalidation rule, snapshot representation, or retained LSP state
changed. Benchmarks were not run because this slice establishes public algebra
and semantics, and the owner requested benchmark runs only when needed.

Naming/guide/architecture/registry/library audit: Prelude owns the sole
container algebra and keeps representation helpers package-internal in a
separate instance module. No duplicate fold, traversal, sequence, or hash
algorithm was introduced. New Solveig production files remain below the
700-line hard limit. No retained Rust type, dependency, unsafe code, lint
suppression, compiler primitive, global state, or library choice changed, so
TYPE_REGISTRY.md and LIBRARIES.md are unchanged. Decision #145 records the
strictness, ordering, instance, hash-coherence, and future-BigInt contract.
Deviations: none.

Next: V2 remains active. Establish the typed host/domain error vocabulary as
the shared contract for the remaining strict data, builder, strong-domain-type,
stream, and persistent-collection work.

### 2026-08-25 — V2 TYPED HOST AND DOMAIN ERROR CONTRACT DONE
Did: Replaced the operation-shaped `IOError` sum with the stable
`HostError HostErrorKind String String` boundary. `HostErrorKind` provides 16
portable causes; the other fields retain the primitive operation and diagnostic
host message. `Task a` is now `IO HostError a`, with documented accessors and
lawful `Eq`/useful `Show`. The VM classifies portable `std::io::ErrorKind`
values, constructs the three-field value only on the scheduler thread, and
keeps every field rooted across GC safe points. A focused table test covers the
classification, and allocation tests prove both operation identity and message
retention. Limited/unlimited text reads retain their own operation identities.

Domain and pure errors: Strict byte decoding now returns `Either Utf8Error
String`; `InvalidUtf8` carries the zero-based invalid byte offset rather than a
platform message. Added showable/equatable `FsError`, `ProcessError`, and
`NetError` wrappers with path/program/endpoint context; completed `EnvError`
host/filesystem cases; and made `HttpError` distinguish validation, transport,
TLS, redirect, response-header/body bounds, timeout/other host failures, and
response decoding. `ParseError custom` has `Show` when `custom` does, and
`TestFailure` now has `Eq`/`Show`, so every public error/failure value has the
general rendering path promised by V2. `std.io` deliberately remains the
concise low-level HostError boundary while domain modules add context.

Structured concurrency: `mapConcurrentlyBounded` is now generic over worker
error `e` and returns `IO (ConcurrentError e) [b]`, distinguishing
`ConcurrentInfrastructure HostError` from `ConcurrentWorker e`. It fails fast
on the first observed worker failure, cancels and joins the remaining scoped
workers, and still returns successful results in input order.
`concurrentHostError` is the explicit convenience conversion for Task workers.
The runtime corpus proves preservation of a custom worker error and separate
invalid-pool infrastructure failure. Release Radar and tutorial projects use
the explicit Task conversion where appropriate.

Migration and documentation: Migrated Prelude/std, every hermetic fixture,
examples, tutorial-owned programs, README, IO/error/concurrency/VM/Prelude/std
references, hover/signature expectations, and generated type/runtime snapshots.
The HTTP loopback suite retains the distinctions its old primitive constructors
had, now at the owning `HttpError` layer. Release Radar's deterministic local
40-repository acceptance passed under GC stress and visibly completed requests
out of input order; this run measured roughly 2x faster than its sequential
comparison. No live network correctness test or benchmark suite was run.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 144 root integration tests, all four runtime-golden
shards, loopback HTTP, tutorial projects, 23 formatter unit tests plus both
repository/generated corpus checks, 35 default LSP tests with its explicit
stress tier ignored as designed, 41 syntax tests, 51 VM tests plus one child
fixture ignored as designed, and every crate/unit/doc test); VM GC stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 51 pass); fmt=pass (`cargo fmt
--all -- --check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); `git diff --check`=pass; no `*.snap.new` remains. The 1,000-edit
retained-state gate is n/a because no compiler cache, compilation snapshot,
invalidation policy, or retained LSP state changed. Benchmarks were not run:
the owner requires selective benchmark runs and this slice changes semantics
and public vocabulary rather than an algorithm or representation.

Naming/guide/architecture/registry/library audit: Public names retain
Haskell-style `Show`, `Either`, and typed `IO e a`; there is no `Display`,
Rust-shaped `Result`, errno surface, compatibility alias, or second pool.
Prelude owns the stable host vocabulary, std modules own domain context, the
driver owns primitive schemes, and the VM owns only host classification and
heap construction. Existing Rust types gained only the necessary failure
variant/roles; TYPE_REGISTRY.md updates the worker and HTTP boundary rows.
Decision #146 records the contract. No dependency, unsafe code, suppression,
global state, or library choice changed, so LIBRARIES.md is unchanged.
Deviations: none.

Next: V2 remains active. Complete its strong domain-value layer as one coherent
slice: validated opaque `Path`, `Duration`, `Instant`, `Port`, `ExitCode`, and
process/request values, while tightening the existing `Url`, `Status`, and
`Header` APIs. Then the strict List/Text/Bytes/builder and scoped Stream work can
depend on those stable types rather than migrating positional strings and
integers twice.

### 2026-08-25 — V2 STRONG DOMAIN-VALUE LAYER DONE
Did: Completed the V2 strong-value migration without changing any raw VM
primitive. Added the shipped and embedded `std.path` module with opaque,
validated `Path` and showable `PathError`; migrated `std.fs` and dotenv file
operations to paths while keeping `std.io` as the concise low-level HostError
boundary established by #146. Filesystem errors now retain `Path`,
`listDirectory` returns paths, and modification times return wall-clock
`SystemTime`.

Time and network: Replaced public timer/clock integers with signed nanosecond
`Duration`, monotonic `Instant`, and distinct `SystemTime`. Unit constructors
and explicit conversions make milliseconds/nanoseconds visible at call sites;
`sleep`, `timeout`, and HTTP policy now consume `Duration`; `measure` is
generic over the worker error type and returns elapsed `Duration`. Added
validated opaque `Port` with `anyPort` for the intentional ephemeral-listener
case, and migrated every socket scope and listener result to `Port`.

Process and HTTP: Added the validated immutable `Process` request with program,
argument accessors and append transformations. `runProcess` and its bounded
form accept that value; process results expose opaque `ExitCode`, with
Haskell-style `ExitSuccess`/`ExitFailure n` rendering and explicit integer
conversion. Tightened existing HTTP values: `Url`, `Header`, `Status`,
`Request`, `Response`, and `HttpLimits` representations are opaque outside
std; named validators, accessors, safe response construction, request
transformations, and named limit transformations replace public positional
constructors. Header value diagnostics now retain the invalid value rather than
the header name.

Proof and migration: Added the hermetic `domain_values` runtime golden covering
valid and invalid path/port/process/status/header/URL construction,
equality/hash coherence, duration units, request inspection, named HTTP policy,
and exit-code behavior. Existing filesystem, process, timer, socket, HTTP
loopback, structured-concurrency, documentation-owned, examples, fixtures, and
generated type/API snapshots use the final surface. Release Radar's
deterministic 40-repository local run passed under GC stress, completed work out
of input order, and measured about 2x faster than its sequential comparison.
No live public network or benchmark suite was run.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 144 root integration tests, all four runtime-golden
shards, the new domain corpus, HTTP loopback, tutorial projects, 23 formatter
unit tests plus generated/repository verification over 181 audited sources, 35
default LSP tests with its stress tier ignored as designed, 41 syntax tests, 51
VM tests plus one child fixture ignored as designed, and every crate/unit/doc
test); VM GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 51
pass); fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo clippy
--workspace --all-targets -- -D warnings`); `git diff --check`=pass; no
`*.snap.new` exists. The 1,000-edit retained-state gate is n/a because no
compiler cache, compilation snapshot, invalidation rule, or retained LSP state
changed. Benchmarks were not run per the owner's selective-benchmark policy;
the Release Radar run was required example verification, not a suite run.

Naming/guide/architecture/registry/library audit: Names follow the approved
Haskell vocabulary and keep future `BigInt` unrelated to unit/host identity.
Each value lives in its owning std module; the driver only enumerates the new
embedded source and the VM retains one raw primitive representation. Public
constructors cannot bypass the validated boundary, no compatibility functions
preserve the old string/integer APIs, and every new production helper has one
definition. The Rust changes add no retained compiler/VM type, unsafe code,
suppression, global state, or dependency, so TYPE_REGISTRY.md and LIBRARIES.md
are unchanged. Decision #147 records the domain and clock contracts.
Deviations: `SystemTime` was added deliberately because the phase requires
wall-clock time to remain distinct from monotonic `Instant`; omitting it would
make the specification internally inconsistent.

Next: V2 remains active. Complete the strict finite-data foundation as one
coherent slice: make public List transformations stack-safe, finish packed
String/Bytes scanning and explicit UTF-8 unit semantics, and add linear
`TextBuilder`/`BytesBuilder` construction. The shared scoped `Stream`
protocol follows on those stable finite representations.

### 2026-08-25 — V2 STRICT FINITE-DATA FOUNDATION DONE
Did: Completed the strict finite-data slice. Prelude `map`, `filter`, `append`,
`concat`, and monadic `filterM`, plus std `take`, `takeWhile`, and `zipWith`,
now use tail-recursive accumulation, stack-safe folds/traversal, and reversal
while preserving result and left-to-right observation order. Existing
tail-recursive `drop`, `dropWhile`, `reverse`, ranges, and `length` complete the
public finite List surface.

Text and bytes: Added packed VM primitives for UTF-8 byte length, exact prefix
testing, byte-position character search, boundary-checked byte slicing, ASCII
trim, bulk String/Bytes concatenation, and explicitly named replacement UTF-8
decoding. Existing String length/index/equality/comparison and byte-set scans
now borrow packed heap data rather than cloning or materializing language
lists; byte-set scans use one fixed membership table instead of a nested
source-by-needle search. `std.text` states scalar versus byte units explicitly,
offers scalar `charAt`/`slice` and exact `byteSlice`, and implements `lines`,
`splitOnce`, prefix, and trim over packed text. Strict `bytesToString` still
returns `Either Utf8Error String`; `bytesToStringReplacing` is the deliberately
separate lossy path.

Construction: Added opaque `TextBuilder` and `BytesBuilder` with lawful
`Semigroup`/`Monoid` instances, constant-time append plans, and stack-safe bulk
finalization through explicit work lists. A new hermetic `finite_data` runtime
golden proves 20,000-element List transformations including `filterM`,
20,000-chunk left-skewed builders, identity/associativity, 40,000-byte packed
miss scans, scalar/byte behavior over multibyte and combining text, exact UTF-8
boundary rejection, and strict/replacement handling of malformed UTF-8. It
passes `--verify-core` normally and with `SOLVEIG_GC_STRESS=1`. Updated the
Prelude, standard-library, IO, and language-basics documentation; generated API
snapshots; formatter corpus count; and the Prelude go-to-definition line
expectation.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 144 root integration tests, all four runtime-golden
shards, 23 formatter unit tests plus both corpus verification tests over 182
audited Solveig sources, 35 default LSP tests with its retained-state stress
tier ignored as designed, 41 syntax tests, 51 VM tests with the child fixture
ignored as designed, and every crate/unit/doc test). Focused finite-data GC
stress=pass (`SOLVEIG_GC_STRESS=1 cargo run -- --verify-core --project-root
tests/golden/run/finite_data`); VM GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo
test -p solveig-vm`, 51 pass); fmt=pass (`cargo fmt --all -- --check`);
clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`); final
`git diff --check`=pass; no `*.snap.new` remains. The 1,000-edit retained-state
gate is n/a because no compiler cache, compilation snapshot, invalidation
policy, or retained LSP state changed. Benchmarks were not run under the
owner's selective-benchmark policy; the slice changes asymptotic algorithms
and proves large-input behavior without asserting a measured speedup.

Naming/guide/architecture/registry/library audit: Public names retain the
approved Haskell vocabulary and expose indexing units rather than a vague text
index. Prelude owns finite List behavior; std owns friendly Text/Bytes and
opaque builders; the driver owns primitive schemes; and the VM owns packed
representation scans and bulk construction. Cohesive byte and numeric builtin
modules keep every changed production Rust file below the 700-line hard limit.
No retained Rust type, dependency, unsafe code, lint suppression, global state,
or library choice changed, so TYPE_REGISTRY.md and LIBRARIES.md are unchanged.
Decision #148 records stack safety, unit, decoding, builder, and future
grapheme contracts. Deviations: none.

Next: V2 remains active. Implement the shared scoped `Stream scope e a`
protocol end to end, including bracketed acquisition/release, typed failures,
backpressure, early consumer termination, cancellation, stack safety, and
finite List/Text/Bytes adapters. Persistent collection work follows once that
resource protocol is stable.

### 2026-08-25 — V2 SCOPED STRICT STREAM FOUNDATION DONE
Did: Added the one opaque strict pull protocol `Stream scope e a` in the new
`std.stream` module. `next` performs only the requested `IO e` pull and returns
`StreamDone` or one `StreamYield` value with its remaining stream. The shared
algebra now includes ordered `map`, `filter`, `take`, `chunksOf`, strict
stack-safe `fold`, sequential `forEach`, explicit `mapError`, and bounded
`toListLimited`. Buffering and pull behavior are part of the public doc
comments: there is no producer thread, hidden queue, prefetch, or second lazy
sequence protocol; resource streams are explicitly single-consumer.

Sources and resources: Added neutral-scope `empty`, `singleton`, and `unfold`,
plus zero-copy finite adapters from List, packed UTF-8 String, and packed Bytes.
One boundary-aware packed String primitive advances `fromText` by Unicode
scalar byte width without materializing `[Char]`. Added
`withFileByteStream`, whose rank-2 callback prevents its byte stream from
escaping and whose bracket closes the file after normal completion, early
return, typed failure, defect, or interruption. Pulls contain at most the
positive configured chunk size and perform no read-ahead; `take` never asks for
the following chunk. Each resource producer hides its raw resource rather than
using a public generic helper that could accidentally stream the resource
itself.

Proof: Added the hermetic `stream_foundation` runtime golden covering a
20,000-value stack-safe fold, mapping/filtering/taking, exact and partial
chunking, empty/singleton sources, Unicode scalar and byte adapters, channel-
observed no-overpull backpressure, ordered effectful iteration, typed failure
mapping, exact/overflow/invalid bounds, early file return, and file cleanup on
typed failure, defect, and killed-thread interruption. A separate diagnostic
golden proves that `Stream scope HostError Bytes` cannot be returned as
`Stream () HostError Bytes`. Both focused runtime and checker cases pass core
verification; the runtime corpus also passes under GC stress. Generated API
and runtime snapshots, the embedded-library inventory, the LSP's copied-library
fixture, formatter corpus count, README, IO/tutorial/standard-library pages,
and a new complete `docs/streaming.md` guide all use the final surface.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including 144 root integration tests, all four runtime and
diagnostic shards, tutorial projects, 23 formatter unit tests plus both
verification tests over 184 audited Solveig sources, 35 default LSP tests with
its retained-state stress tier ignored as designed, 41 syntax tests, 51 VM
tests with one child fixture ignored as designed, and every crate/unit/doc
test). Focused stream GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo run --
--verify-core --project-root tests/golden/run/stream_foundation`); VM GC
stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 51 pass, one
fixture ignored); fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo
clippy --workspace --all-targets -- -D warnings`); final `git diff
--check`=pass; no `*.snap.new` remains. The 1,000-edit retained-state gate is
n/a because no compiler cache, invalidation rule, compilation snapshot, or
retained LSP state changed. Benchmarks were not run under the owner's
selective-benchmark policy: this slice establishes bounded behavior and makes
no measured speed claim.

Naming/guide/architecture/registry/library audit: Stream vocabulary remains
functional and Haskell-compatible where a canonical name exists; `Either` and
typed `IO e` remain distinct from stream validation. Std owns the public
protocol and resource wrapper, the driver owns the primitive scheme and
embedded source inventory, and the VM owns the one packed boundary lookup.
Every changed production Rust file remains below 700 lines. No retained Rust
type, runtime resource representation, dependency, unsafe code, suppression,
global state, or package was added, so TYPE_REGISTRY.md and LIBRARIES.md are
unchanged. Decision #149 records pull, scope, cleanup, buffering, and
single-consumer contracts. Deviations: none.

Next: V2 remains active. Complete the persistent collection family with
`HashMap` and `HashSet` over a persistent HAMT, including a consistent public
collection vocabulary, collision-heavy model tests, persistence and
Eq/Hashable coherence laws, deterministic user-visible traversal/rendering,
and complexity-sensitive coverage. Existing Vector, ordered Map/Set, and Queue
representations remain unless a focused measurement justifies changing them.

### 2026-08-26 — V2 PERSISTENT COLLECTION FAMILY DONE
Did: Added opaque `std.hashmap.HashMap` and `std.hashset.HashSet` as pure
Solveig persistent bitmap-indexed 32-way hash tries. Cached sizes make `size`
constant-time; compact bitmap children bound dispersed lookup/update/removal to
thirteen trie levels; explicit collision buckets state their linear worst case;
and insertion/deletion copy only the search spine while retaining untouched
nodes. The APIs cover empty/singleton construction, size/emptiness, lookup and
membership, persistent insertion/deletion, list construction/conversion,
ordered conversion, keys/values, union, and the complete set algebra. Trie
traversal is defined by ascending hash fragments and collision insertion order;
`toAscList` and `Show` provide canonical sorted output. Commutative entry
hashing is order-independent and needs no artificial `Ord` constraint.

Collection coherence: Removed the public `std.map.Entry` wrapper and migrated
real std, JSON, benchmark, Release Radar, documentation, and golden consumers
to ordinary `(key, value)` tuples. Added `isEmpty`, lawful deterministic
`Foldable`/`Traversable`/`Eq`/`Show`/`Hashable` instances across ordered Map,
Set, Vector, Queue, HashMap, and HashSet where the abstraction supports them.
Map and Vector traversal preserve their existing persistent shape directly;
HashSet intentionally has no `Functor` because transformed elements require
rehashing. Existing AVL sequence/map, ordered-set wrapper, and two-list queue
representations remain unchanged because this slice makes no measured claim
that would justify replacing them.

Proof and migration: Added the hermetic `hash_collections` runtime golden with
a constant-hash adversary, replacement/deletion persistence, ordered-Map model
agreement over 2,000 mixed operations, signed `Int` hash boundaries,
order-independent equality/hash/rendering, traversal success/failure, set
algebra, and a 10,000-entry stack/complexity-sensitive case. The fixture passes
`--verify-core` normally and with `SOLVEIG_GC_STRESS=1`. Existing collection
goldens now cover the added lawful instances. Refreshed runtime and generated
type/API snapshots, embedded-library and LSP copied-library inventories, and
standard-library documentation. Formatter corpus verification passes over all
187 audited Solveig sources. Measured test-fixture timing was 1.52 seconds
against the ordinary roughly 0.75-second project-check unit, so the existing
weighted four-shard scheduler records it at weight 2.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all 148 root integration tests, four runtime-golden
shards, 187-source formatter verification, 35 default LSP tests with its
retained-state stress tier ignored as designed, 41 syntax tests, and 51 VM
tests with its child fixture ignored as designed); focused collection GC
stress=pass (`SOLVEIG_GC_STRESS=1 target/debug/solveig --verify-core
--project-root tests/golden/run/hash_collections`); fmt=pass (`cargo fmt --all
-- --check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); final `git diff --check`=pass; no `*.snap.new` remains. The retained
LSP 1,000-edit stress tier is n/a because no retained compiler/LSP state or
invalidation policy changed. No performance benchmark was run under the
owner's selective-benchmark policy; the only timing was required runtime-test
shard calibration.

Architecture/registry/library audit: High-level semantics and representations
remain in the explicit `std.hashmap`/`std.hashset` Solveig modules; the driver
only inventories their embedded fallback sources. No Rust runtime type,
primitive scheme, compiler cache, dependency, package, unsafe code, lint
suppression, or global state changed, so TYPE_REGISTRY.md and LIBRARIES.md are
unchanged. Decision #151 records representation, collision, observation,
hash-coherence, and future-key contracts. Deviations: none.

Next: V2 is complete. Start V3 by completing the practical
filesystem/path/process/time/randomness slice on the shared `Path`, domain
error, `Duration`/clock, builder, and scoped-stream foundations before layering
the structured concurrency/testing and parser/JSON/HTTP/networking facades.

### 2026-08-26 — WORKSPACE TEST-HARNESS PERFORMANCE PASS DONE
Did: Kept the complete test surface while removing repeated compiler work.
The LSP diagnostic golden now compares publications with the already-retained
workspace check instead of compiling every fixture twice. Editor token sweeps
compile Scry once and divide Smoke across three retained compilations instead
of compiling both projects in every shard; hover snapshots retain one
compilation per project. The four tutorial projects are independent tests and
therefore run concurrently. Empty Rust test harnesses for the root binary,
driver library, and IDE library are disabled after confirming that those
targets contain no unit tests. Empty doctest targets are disabled for every
workspace library after a source audit and a complete pre-change workspace run
both confirmed that the repository contains zero Rust doctests.

Runtime scheduling: Added opt-in per-fixture timing and a deterministic greedy
weighted assignment for the existing four golden shards. A coverage invariant
proves that weighted sharding selects every input exactly once. Only Solveig
workspace crates use test-profile `opt-level = 1`; dependencies retain Cargo's
normal test profile, avoiding the broad rebuild cost of optimizing the entire
dependency graph. Full-suite contention exposed that `spawn_interleave` used a
busy-work count as an implicit join; it now waits for both worker channel
acknowledgements while retaining the same concurrent output contract.

Measured warm results on the same machine: runtime goldens 65.13s -> 20.36s
(69% faster); exhaustive editor sweeps 30.43s -> 8.18s (73% faster); LSP crate
35.66s -> 23.20s end to end (35% faster); complete root integration 143.88s ->
55.96s (61% faster), with all 148 tests passing. The scoped profile required
one 4m58s rebuild of Solveig crates after changing the profile; subsequent
focused builds completed in about one second. No test, fixture, snapshot, or
assertion was removed.

Suites: focused weighted runtime, editor, tutorial, LSP, affected spawn shard,
and complete root integration checks pass. The clean warm
`cargo test --workspace` passes in 59.87s, down from the recorded 3m38s warm
baseline (73% faster), including all 148 root integration tests, every real
crate/unit/corpus test, 35 default LSP tests with its retained-state stress tier
ignored as designed, and 51 VM tests with its child fixture ignored as
designed. Build=pass (`cargo build --workspace`); fmt=pass (`cargo fmt --all --
--check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`). GC stress is n/a because no VM, lowering, heap, or production
runtime code changed. The retained LSP 1,000-edit stress tier is n/a because
production retained-state ownership and invalidation did not change.
Benchmarks were not run; the only measurements were the test groups directly
optimized here.

Architecture/registry/library audit: This pass changes test orchestration and
Cargo test code generation only. It adds no package, dependency, unsafe code,
lint suppression, compiler cache, retained global state, or public Solveig API,
so TYPE_REGISTRY.md and LIBRARIES.md are unchanged. Decision #150 records the
test-profile, sharding, and isolation policy. Deviations: none.

Next: V2 is complete. Start V3 by completing the practical
filesystem/path/process/time/randomness slice on the shared `Path`, domain
error, `Duration`/clock, builder, and scoped-stream foundations before layering
the structured concurrency/testing and parser/JSON/HTTP/networking facades.

### 2026-08-26 — V3 PATH AND FILESYSTEM SLICE DONE

Did: Replaced stringly path manipulation with the platform-aware `std.path`
algebra (`joinPath`, `(</>)`, `parent`, `fileName`, `extension`, lexical
`normalise`, `isAbsolute`, and `isRelative`) backed by host path primitives.
Completed the practical `std.fs` facade with Path-typed strict and explicitly
bounded text/byte reads, writes and appends, plus scoped byte, UTF-8 text, and
line streams. Convenience reads remain unbounded for ordinary trusted files;
the bounded and streaming forms are available when input size is not trusted.

Correctness and performance: Text decoding now distinguishes malformed UTF-8
from host filesystem failures. The incremental decoder retains only an
incomplete scalar suffix between chunks and reports absolute byte offsets.
Line streaming handles LF, CRLF, blank lines, and a final unterminated line;
`BytesBuilder` keeps long-line construction linear instead of repeatedly
copying prefixes. Atomic text and byte replacement use a sibling, exclusively
created temporary file, flush it before one rename, preserve observable target
permissions, clean up on failure, and never emulate replacement with a
delete-then-rename gap. Blocking filesystem work remains on the bounded worker
pool, while scoped streams close on success, typed failure, defect,
interruption, and early return.

Proof and documentation: Added the hermetic `filesystem_practical` runtime
golden covering path algebra, strict/bounded/stream equality, a multibyte UTF-8
scalar split across chunks, CRLF and blank-line behavior, byte counts, atomic
replacement, malformed UTF-8 offsets, and cleanup. Updated the existing
filesystem fixture for the richer error type, refreshed the public API/type
snapshots, and documented path, trusted/untrusted read, streaming, UTF-8, and
atomic-write contracts in the IO guide, standard-library reference, and
tutorial. Formatter corpus verification now covers all 188 Solveig sources.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all 148 root integration tests, 188-source formatter
verification, 35 default LSP tests with its retained-state stress tier ignored
as designed, 41 syntax tests, and 51 VM tests with its child fixture ignored as
designed); focused runtime and core verification=pass; filesystem GC
stress=pass (`SOLVEIG_GC_STRESS=1 cargo run -- --verify-core --project-root
tests/golden/run/filesystem_practical`); fmt=pass (`cargo fmt --all --
--check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); final `git diff --check`=pass; no `*.snap.new` remains. Benchmarks
were not run under the owner's selective-benchmark policy.

Architecture/registry/library audit: The public boundary is expressed in
Solveig and reuses the existing `Path`, `IO`, `Stream`, `Bytes`, `BytesBuilder`,
worker-pool, and rank-2 scope machinery. Rust additions are limited to
platform path operations, incremental UTF-8 inspection, and the atomic host
operation that Solveig cannot implement safely. No dependency, package,
ambient global, unsafe code, lint suppression, second stream protocol, or lazy
IO abstraction was added. TYPE_REGISTRY.md records the retained atomic-write
operands and copied worker request; Decision #152 records the public and host
boundary contracts. Deviations: none.

Next: Continue V3 with the typed process request and result facade: arguments,
Path-typed working directory, environment policy, standard-input and output
capture/streaming choices, timeout and cancellation, scoped concurrent stdout
and stderr consumption, and unconditional child reaping.

### 2026-08-27 — V3 TYPED STRICT PROCESS SLICE DONE

Did: Replaced the string-and-argument process primitive with an opaque,
validated `Process` request. Its Solveig representation now separates the
command, working-directory policy, inherited-or-empty environment plus
normalized sets/removals, standard input, and stdout/stderr retention policies
into semantic data types instead of one unreadable positional constructor or
aliases that would not distinguish same-typed fields. Immutable transformations
cover arguments, typed `Path` cwd and restoring logical-cwd inheritance,
environment inheritance/clearing/sets/removals, binary or UTF-8 stdin, and
capture/discard for each output stream.

Runtime and safety: Added one configured process request primitive whose
retained VM state is a single rooted tuple value and whose worker request owns
only copied Rust data. Relative cwd and executable paths resolve against the
runtime's logical cwd; environment inheritance starts from the runtime-local
map before deterministic removals and sets. Nonempty stdin is written while
stdout and stderr are drained concurrently. Discarded streams retain no bytes;
captured streams are binary-safe and are either explicitly bounded per stream
or deliberately unrestricted. Pipe failure, output overflow, interruption,
timeout, and shutdown all signal the worker retaining sole `Child` ownership,
which terminates and reaps the direct child. Results now contain `Bytes`, with
explicit strict UTF-8 accessors returning `Either Utf8Error String`; added the
missing lawful `Eq Bytes` primitive/instance so requests and results remain
equatable. `runProcessTimeout` reuses structured task cancellation rather than
adding a second timer or cancellation mechanism.

Proof and documentation: Expanded the hermetic self-subprocess golden to cover
exact arguments, logical cwd, environment override/removal, stdin, simultaneous
stdout/stderr capture, byte equality, exact bounded success, overflow,
discarded stderr, timeout, non-zero status, and spawn failure. Refreshed the one
authorized contextual process-error snapshot and the public/inferred API
snapshots. Updated the IO guide, standard-library reference, tutorial, and
editor fallback docs for opaque configuration, binary output, explicit UTF-8,
bounds/discard, timeout, cancellation, and direct-child reaping.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all 148 root integration tests, repository formatter
verification, 35 default LSP tests with its retained-state stress tier ignored
as designed, 41 syntax tests, and 51 VM tests with its child fixture ignored as
designed); focused runtime goldens=pass; focused process acceptance with core
verification=pass; VM GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p
solveig-vm`, 51 passed and the child fixture ignored as designed); focused
process acceptance under GC stress=pass; fmt=pass (`cargo fmt --all --
--check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); final `git diff --check`=pass; no `*.snap.new` remains. Benchmarks
were not run under the owner's selective-benchmark policy.

Architecture/registry/library audit: `std.process` owns the public immutable
facade; `solveig-driver` owns its primitive scheme; and `solveig-vm` alone owns
VM decoding, worker scheduling, pipes, cancellation, and host child lifetime.
The existing `IO`, `Duration`, `Path`, `Bytes`, worker pool, and structured
timeout machinery are reused. TYPE_REGISTRY.md updates the process request,
signal, and result boundaries; Decision #153 records the strict process and
binary-capture contracts. No package, dependency, shell, ambient global,
unsafe code, lint suppression, finalizer, duplicate timer, or fake buffered
stream abstraction was added. Deviations: live streaming is deliberately the
next slice because it requires a scoped long-lived child resource rather than
post-completion buffers.

Next: Continue V3 with genuine scoped process pipes: a `withProcess`-style
long-lived child resource, bounded stdin/stdout/stderr chunks with backpressure,
live concurrent stream consumption, explicit early close/termination, timeout
and interruption cleanup, and unconditional reaping. Reuse the V2 rank-2
`Stream` contract; do not present captured buffers as streaming.

### 2026-08-27 — V3 SCOPED PROCESS PIPES DONE

Did: Added genuine live subprocess IO through rank-2-scoped
`withProcess : Int -> Process -> (forall scope. ProcessHandle scope -> IO
ProcessError a) -> IO ProcessError a`. `processStdout` and `processStderr`
expose the existing scoped
`Stream` abstraction; `writeProcessStdin` and idempotent
`closeProcessStdin` provide interactive input; `waitProcess` preserves unread
captured pipes; and `terminateProcess` reaps the direct child while leaving
captured pipes drainable to EOF. The positive chunk size bounds each output
pull and each input write. Captured output performs no read-ahead, while output
selected for discard drains eagerly so an ignored full pipe cannot deadlock the
child. Public `Process` storage remains readable as nested semantic command,
cwd, environment, input, and output-policy data types rather than an unlabeled
same-typed field list; aliases were not used because they would not prevent
misordered values.

Runtime, ownership, and cleanup: Added a compiler-known opaque `ChildProcess`
identity and a monotonic runtime side table. One host manager retains sole
ownership of each `Child`; independent scoped stdin/stdout/stderr pipe threads
permit concurrent progress without occupying the bounded general IO worker
pool or adding an async runtime. Each pipe executes explicit operations
sequentially and acknowledges reads/writes only after their host operation
completes.
Scope exit, spawn cancellation, blocked-operation interruption, typed failure,
explicit close, runtime shutdown, and early callback return all converge on
termination when necessary, direct-child wait, pipe shutdown, and thread joins
before cleanup completes. Request ownership, typed cancellation, and an
optional closing child resource are now held by one `RequestSlot`, avoiding
parallel vectors whose indices had to remain synchronized. The implementation
honestly costs one manager and up to three pipe threads per live child, so
structured concurrency should bound simultaneous process scopes; no parallel
speed claim is made.

Proof and documentation: Expanded the hermetic self-subprocess fixture with
alternating stdout/stderr bursts larger than ordinary pipe capacity, eager
discard, streamed input, maximum-chunk rejection, wait-before-drain,
idempotent stdin close, explicit termination, timeout, and EOF behavior. Added
a checker golden proving that a scoped `ProcessHandle` cannot escape its
callback and a VM cancellation test proving that interruption terminates,
reaps, closes, and joins a live child. Fixed tuple primitive decoding for the
optimized two-field heap representation exposed by the streamed-input request.
Diagnostics without source labels now render a useful message instead of
failing the reporter, with a focused unit test. Updated the IO guide,
standard-library reference, streaming contract, tutorial, and VM guide with
the exact concurrency, single-consumer, buffering, cleanup, and direct-child
ownership contracts. Refreshed the generated API/inferred type snapshots and
authorized runtime/diagnostic goldens; no pending snapshot remains.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all 148 root integration tests, repository formatter
verification, 35 default LSP tests with its retained-state stress tier ignored
as designed, 41 syntax tests, and 52 VM tests with its child fixture ignored as
designed); focused process acceptance with core verification=pass; VM GC
stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 52 passed and the
child fixture ignored as designed); focused process acceptance under GC
stress=pass; fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo
clippy --workspace --all-targets -- -D warnings`); final `git diff
--check`=pass; no `*.snap.new` remains. Benchmarks were not run under the
owner's selective-benchmark policy.

Architecture/registry/library audit: `std.process` owns the public immutable
and scoped facade; `solveig-driver` owns primitive schemes; and `solveig-vm`
alone owns request decoding, scheduling, child identity, pipe commands,
cancellation, and host lifetime. The existing `Task`, `Duration`, `Path`,
`Bytes`, structured timeout, and V2 rank-2 `Stream` machinery are reused.
TYPE_REGISTRY.md records `ProcessInput`, `ProcessHandle`, `ChildProcessId`,
`StreamingProcess`, pipe/control commands, and `RequestSlot`; Decision #154
records the live-pipe contract. No package, dependency, ambient global, unsafe
code, lint suppression, finalizer, shell, second stream protocol, second timer,
or async runtime was added. Deviations: none.

Next: Continue V3 by completing the time and randomness part of the practical
outside-world foundation: audit and finish typed `Duration`, monotonic
`Instant`, and wall-clock values and conversions; then expose deterministic,
explicitly seeded pseudorandom generators separately from cryptographic host
randomness. Preserve deterministic tests and keep units and determinism out of
bare `Int` APIs before moving to V3 structured concurrency and testing.

### 2026-08-28 — V3 TIME AND RANDOMNESS FOUNDATION DONE

Did: Audited the complete L4/V2 clock and random surface and retained its sound
core: the scheduler-owned `TimerClock` remains the sole real/virtual clock,
`Duration`, monotonic `Instant`, and Unix-epoch `SystemTime` remain distinct
opaque values, and immutable `StdGen` remains the published SplitMix64
transition with explicit next-state threading. Completed the typed time facade
with `durationToSeconds`; made microsecond, millisecond, and second construction
and both clock-domain differences saturate at signed nanosecond bounds rather
than reaching overflowing `Int` operations; and corrected the remaining
user-facing documentation that described public sleep/timeout as bare
milliseconds.

Cryptographic separation: Added
`secureRandomBytes : Int -> IO SecureRandomError Bytes`. Negative byte counts
fail as typed domain data before host work; host failures retain `HostError`.
The inert VM action uses the existing request table and bounded blocking worker
pool, fallibly reserves an initialized byte buffer, and delegates only the
portable OS entropy boundary to `getrandom` 0.4.3. It does not read or mutate
`StdGen`, the runtime-local clock-seeded `RandomSeeder`, timers, deterministic
scheduler state, or global state. Seeded pseudorandom programs remain exactly
reproducible; cryptographic bytes are explicitly unseeded and nondeterministic.

Proof and documentation: Extended the virtual-time golden with unit conversion
and both-bound saturation checks while retaining its exact 5,000,000 ns clock
deltas. The existing SplitMix golden continues to pin fixed integers, unbiased
inclusive ranges, deterministic fresh-generator seeding, and invalid bounds.
Added a hermetic secure-random golden covering exact 32-byte and zero-byte
results plus typed negative-count recovery without snapshotting entropy.
Refreshed public/inferred API snapshots and documented clock domains, unit
conversion, saturation, seeded reproducibility, cryptographic use cases,
nondeterminism, worker ownership, and failure semantics in the IO, concurrency,
standard-library, and VM guides. Formatter verification now covers all 189
Solveig sources.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all 148 root integration tests, 189-source formatter
verification, 35 default LSP tests with its retained-state stress tier ignored
as designed, 41 syntax tests, and 52 VM tests with its child fixture ignored as
designed); focused runtime goldens=pass; VM GC stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 52 passed and the child fixture
ignored as designed); secure-random acceptance with core verification under GC
stress=pass; fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo
clippy --workspace --all-targets -- -D warnings`); final `git diff
--check`=pass; no `*.snap.new` remains. Benchmarks were not run because no
performance claim or representation choice required them.

Architecture/registry/library audit: `std.time` owns unit and clock-domain
policy, `std.random` owns seeded and secure public semantics,
`solveig-driver` owns primitive schemes, and `solveig-vm` alone owns the inert
action, bounded-worker request, host entropy call, and scheduler-safe `Bytes`
allocation. TYPE_REGISTRY.md records the secure byte request boundary;
LIBRARIES.md records `getrandom`; Decision #155 records the saturation,
determinism, security, and dependency contracts. No second clock, timer,
scheduler, worker pool, PRNG, heap representation, global generator, unsafe
code, or lint suppression was added. Deviations: none.

Next: Continue V3 with the structured concurrency and testing slice: audit raw
spawn versus scoped ownership, complete bounded traversal and distinct
ordered/completion-order results over the existing channels, then extend
`std.testing` with deterministic explicit generators and resource-aware helpers
without adding global registration or a second execution architecture.

### 2026-08-28 — V3 STRUCTURED CONCURRENCY AND TESTING DONE

Did: Audited raw spawn, scoped child ownership, bounded traversal, and the
existing testing surface. Retained `std.thread.spawn` as the explicitly
low-level detached primitive and retained `withThread` as the basic scope that
cancels and joins its child; no second thread identity or runtime join protocol
was needed. Replaced the order-ambiguous `mapConcurrentlyBounded` export with
`mapConcurrentlyBoundedOrdered` and
`mapConcurrentlyBoundedCompletionOrder`, migrated every library, example, and
documentation call site, and implemented both over one shared pool. The job
channel now has worker-count capacity, so the scoped feeder receives real
backpressure rather than queueing the complete input. The finite result channel
is bounded by input length, worker errors remain `ConcurrentWorker e`, setup and
channel errors remain `ConcurrentInfrastructure HostError`, and first observed
failure or caller interruption cancels and joins the feeder and all workers.

Testing: Extended `std.testing` with opaque pure `Gen a` values backed only by
explicit immutable `StdGen` transitions. Added fixed, mapped, paired, inclusive
integer, and fixed-length list generators; invalid integer bounds and negative
list lengths return `Nothing`. `checkProperty` requires an exact positive case
count and caller-owned initial generator, returns the next state on success,
and reports the one-based failing case and shown value. Added `assertIO` and
`assertWithResource`; the resource form uses the existing `bracket`, preserves
the action error type, and releases after every scope exit path without a test
registry, discovery convention, shrinking runtime, or alternate executor.

Proof and documentation: Expanded the structured-concurrency golden with
distinct ordered and completion-order results. Completion order is forced by
typed channel gates rather than timing, and a separate handshake proves that a
two-worker pool cannot start its third operation before one active operation is
released. Existing custom worker failure, invalid bound, peer cancellation,
cleanup, and virtual-time measurement coverage remains. Added the hermetic
`testing_generators` golden, pinning the composed fixed-seed sequence, equal
repeated generation, pair/list/map/constant composition, invalid generator
rejection, property success, reproducible property failure text, invalid case
count, and bracketed release. Updated the README, concurrency/error/std
references, tutorials, documentation-owned programs, Release Radar, public API
snapshots, and the 190-source formatter corpus.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all 148 root integration tests, 190-source formatter
verification, 35 default LSP tests with its retained-state stress tier ignored
as designed, 41 syntax tests, and 52 VM tests with its child fixture ignored as
designed); focused runtime and type goldens=pass; VM GC stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 52 passed and one child fixture
ignored as designed); both structured-concurrency and testing-generator
acceptance programs pass direct core verification under GC stress; fmt=pass
(`cargo fmt --all -- --check`); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); final `git diff --check`=pass; no `*.snap.new`
remains. Benchmarks were not run because this slice makes no throughput claim or
representation choice.

Architecture/registry/library audit: `std.task` owns structured lifetime,
ordering, backpressure, and worker-error policy; `std.testing` owns pure test
values, deterministic generation, and resource-check convenience;
`solveig-vm` remains the sole owner of the unchanged channel, process,
scheduler, interruption, heap, and `StdGen` mechanisms. The implementation
reuses `withThread`, `bracket`, typed channels, virtual time, `ConcurrentError`,
and explicit SplitMix state. TYPE_REGISTRY.md records `Gen`; Decision #156
records the ordering, queue, scope, generator, and runner contracts. No Rust
runtime code, dependency, unsafe code, lint suppression, global state, second
queue, second scheduler, second PRNG, or second test runner was added.
Deviations: none.

Next: Continue V3 with the parser and JSON slice. Audit the existing generic
`Parser input customError value` and JSON implementation, then add ergonomic
text, bytes, token-list, and scoped-stream parser facades plus symmetric JSON
`Encoder`/`Decoder` values, required/optional field and tagged-variant
combinators, path-aware failures, explicit defaults, and exact-number
conversion without adding a second parser, stream, builder, or full-tree-only
decoding path.

### 2026-08-31 — V3 PARSER AND JSON CODECS DONE

Did: Audited and retained the generic Parser input/custom-error engine and the
existing bounded byte-level JSON grammar. Added complete text, byte, and
token-list facades plus demand-driven parseStream over the existing scoped
Stream protocol. Producer failures remain in IO e; grammar failures remain in
Either (ParseError custom) value. Empty chunks, final EOF, early rejection, and
resumable custom-error mapping preserve the original consumption/commitment
semantics. Documentation explicitly states that StreamInput retains all supplied
tokens until parsing ends: incremental input and cut are not bounded-memory
claims.

Completed opaque Encoder a, Decoder e a, FieldDecoder e a, field encoders, and
tagged-variant encoders. Required, optional, nullable, and explicitly defaulted
values remain distinct. DecodeError e preserves application validation data
without requiring Show; validateDecoder and mapDecoderError keep paths and JSON
policy errors intact. Direct primitive/homogeneous decoding remains available;
heterogeneous record/tagged composition reuses one bounded Json value at that
boundary. Direct and value decoding carry field/index paths, while syntax
positions and contexts remain owned by ParseError. Encoders construct the
existing Json representation and reuse its deterministic limit-aware renderer.
jsonNumberToInt converts decimal/exponent spellings exactly with signed-range
checks, including long significands and extreme exponents, without Float.
Array value conversion uses strict tail-recursive accumulation.

Proof and documentation: Expanded the existing parser/JSON acceptance packages
with scoped three-byte file chunks, empty chunks, typed upstream failure, early
rejection without read-ahead, and custom-error mapping across suspension. JSON
coverage pins records/defaults, tagged round trips, typed validation without a
Show instance, direct/value path agreement, mapped errors, duplicate/tag encoder
conflicts, unmatched variants, nested encoding failure, exact Int boundaries,
3,000-digit decimal scaling, and a 20,000-element value-codec round trip.
Preserved every prior golden output and added the new observations. Refreshed
checked/inferred API snapshots and the standard-library, streaming, tutorial,
and API-doc coverage.

Suites: build=pass (cargo build --workspace); tests=pass (cargo test --workspace,
including all 148 root integration tests, the 190-source formatter corpus,
35 default LSP tests with the retained-state endurance tier ignored as designed,
41 syntax tests, and 52 VM tests with its child fixture ignored as designed);
focused runtime goldens=pass (four shards); type goldens=pass (three tests);
VM GC stress=pass (SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm, 52 passed and one
fixture ignored); both parser/JSON acceptance programs pass --verify-core under
GC stress; fmt=pass (cargo fmt --all -- --check); clippy=pass (cargo clippy
--workspace --all-targets -- -D warnings); git diff --check=pass; no .snap.new
remains. Solveig formatting and corpus round-trip verification passed.
Benchmarks were not run: no representation change or performance claim needed
them. No commit was made, as requested.

Architecture/registry/library audit: std.parser owns the facade and custom-error
mapping; std.json owns codecs, JSON policy, paths, and exact conversions.
Existing parser containers, Either operations, list append, scoped streams,
domain errors, and rendering remain the only implementations of those
mechanisms. No Rust runtime/lowering/heap change, dependency, unsafe code, lint
suppression, global registry, new stream, parser, scheduler, or builder was
added. TYPE_REGISTRY.md records the codec, object-component, path, and typed
decoder-error contracts; Decisions #157–158 record the design and migration.
Guide §§10–11 and Architecture §4 audited. The independent function-valued
projection alias ICE is minimized and logged in the unscheduled Backlog and
Decision #159; codec eliminators use explicit applications and pass their
runtime coverage. That compiler defect is not claimed fixed.

Next: Continue V3 by auditing HTTP request/response bodies, then complete scoped
upload/download with explicit replay/redirect and cleanup policies. Reuse the
existing HTTP/TLS host machinery, typed errors, Duration, Bytes, builders, and
Stream scopes; then address the remaining DNS/TLS/TCP/UDP gaps. The independent
callable-alias repair remains unscheduled pending owner sign-off.

### 2026-08-31 — V3 SCOPED HTTP DOWNLOADS DONE

[x] Audit HTTP bodies and complete the scoped response-download half (Decision
#160). std.http owns rank-2 Stream scopes and policy; solveig-vm owns bounded
worker reads and Handle cleanup; solveig-driver only supplies the primitive
scheme. Acceptance: binary/framing/status/redirect and byte-bound tests, early
return/error/defect/cancellation cleanup, escape rejection, workspace gates and
VM GC stress. Streamed uploads and their replay policy remain next.

Implemented: Added `std.http.withResponse` and `withResponseWith`, exposing
status, headers, and a fresh rank-2 `Stream scope HttpError Bytes` before the
body is consumed. Default pulls are 32 KiB; explicit pulls require a positive
byte count. Each demand issues one bounded read through the existing worker
pool and Handle table. A worker-owned HttpBody retains the cumulative response
allowance across pulls and uses one detection byte only when EOF is demanded
after exhausting it. Limit failure drops the transport and remains terminal.
Strict and scoped responses share one request/TLS/redirect acquisition path.
Status and headers are allocated with the body value rooted for moving GC.

Normal return, typed failure, defect, and cancellation close unread bodies
without draining them. Cancellation during acquisition tombstones the request
and closes a late body on its owning worker. Already-blocked reads retain the
original whole-request deadline, and cleanup queues behind them; idle scopes
do not occupy a worker. Ureq's typed body-timeout cause is normalized to the
existing portable TimeExpired host-error kind. No instantaneous cancellation
or zero protocol read-ahead is claimed.

The immediate callback-defect acceptance test exposed a real common bracket
bug: strict evaluation could apply `use resource` before installing finallyIO.
Both use and release construction now run through existing bind/pure actions
inside the installed cleanup scope. A dedicated golden proves release after a
use-construction defect and use-before-release-construction failure. This is a
shared resource fix, not a redesign of completed scoped processes.

Proof and documentation: The hermetic loopback fixture gates headers and first
binary demand through separate acknowledgments, proves per-pull and cumulative
bounds, and covers empty/exact/overflow/truncated bodies, redirects, early
return, typed failure, immediate defect, cancellation, and blocked-read timeout.
Three host-body unit tests pin binary pulls, repeated EOF/terminal overflow,
zero limits, and timeout classification. A diagnostic fixture rejects response
scope escape. Updated HTTP, streaming, error, standard-library, and networking
tutorial references, API-doc assertions, public/inferred type snapshots, and
the audited 191-source formatter corpus. Existing runtime outputs are preserved
apart from the intentional additional HTTP invalid-chunk observation.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, exit 0, including all 149 root integration tests, the 191-source
formatter corpus, 35 default LSP tests with its retained-state endurance tier
ignored as designed, 41 syntax tests, and 55 VM tests with its child fixture
ignored as designed); focused HTTP integration=pass (two tests); HTTP integration
under GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo test --test integration
a4_http_runtime`, two tests); VM GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo test
-p solveig-vm`, 55 passed and one fixture ignored); runtime goldens=pass (four
shards); type goldens=pass (three tests). Bracket acceptance passes direct core
verification normally and under GC stress. Final fmt=pass (`cargo fmt --all --
--check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`);
git diff --check=pass; no `.snap.new` remains.

Architecture/registry/library audit: std.http owns public HTTP policy and rank-2
scope composition; std.task owns shared resource lifetime; solveig-vm owns host
body storage, bounded reads, worker routing, cancellation, and heap allocation;
solveig-driver only registers the primitive type. The existing large IO modules
were split by request data, blocking execution, and VM resume responsibilities
without creating new mechanisms. TYPE_REGISTRY.md records HttpBody, the generic
HttpResponse body stages, and the Handle extension; Decision #160 records the
slice and discovered defects. Guide §§10–11 and Architecture §4 audited. No new
dependency, unsafe code, lint suppression, global state, scheduler, timer,
stream representation, builder, or connection pool. Benchmarks are unnecessary
because no performance claim is made; retained-LSP-state endurance is not
applicable. No commit was made. The independent callable-arity defect remains
unfixed; the fixture uses a named fold function rather than its curried
tuple-pattern-lambda trigger.

Next: Continue V3 by completing HTTP request bodies for strict bytes/text,
builders, files, and scoped Stream inputs, with explicit replay/redirect and
cancellation/cleanup policies. Reuse the completed response scopes, existing
HTTP/TLS host machinery, typed errors, Duration, Bytes, builders, and Stream
protocol; then address the remaining DNS/TLS/TCP/UDP gaps. The independent
callable-arity repair remains unscheduled pending owner sign-off.

### 2026-08-31 — V3 PRACTICAL HTTP REQUESTS AND UPLOADS IN PROGRESS

[~] Owner approved the direct `url` dependency on 2026-09-01 (Decision #162).
Complete the HTTP request-body/replay slice and the owner's requested
Requests-like public ergonomics. Preserve the completed scoped-download and
bracket behavior. Acceptance: URL-only common verbs; optional named request
configuration; separate buffered-body limits and streamed transfer quotas;
strict bytes/text, JSON/form, builder, file, and scoped-stream uploads;
documented redirect/replay rules; hermetic partial-transfer, resource cleanup,
cancellation, and public API tests; full workspace and GC-stress gates.

Ownership: std.http owns convenience, typed request policy, body adaptation, and
scopes; solveig-vm owns the maintained HTTP/TLS transport and the host upload
bridge; solveig-driver only registers primitive signatures. Work started from a
clean tree at d703248 (scoped HTTP response streaming). The `url` dependency for URI
resolution and query/form encoding is now approved and declared directly by
solveig-vm. No completion or benchmark claim is made.

Draft progress is preserved in HTTP_REQUESTS_DESIGN.md and the unexported
std.http.types/options modules; the old public facade has not been switched.
Host response state now distinguishes unbounded totals from bounded/terminal
quotas, while existing callers still supply their original bound. The four
focused HTTP-body unit tests pass, including the new unbounded-total/bounded-pull
case. The existing HTTP surface acceptance passes direct --verify-core with its
unchanged output; the command also built successfully. Rust formatting and
git diff --check pass. The draft Solveig sources were formatted through the
formatter's stdin path because its file-edit path refuses bundled dependency
sources even with lib/std selected. No `.snap.new` remains. Full workspace,
snapshot migration, clippy, and GC-stress
gates remain required after the implementation is finished; this is not a
completed milestone. No dependency was added and no commit was made.

Next: Complete the public facade, upload bridge,
replay/redirect implementation, migrations, documentation, and all acceptance
gates listed in HTTP_REQUESTS_DESIGN.md. Do not restart the completed scoped
download or process slices.

### 2026-09-02 — V3 PRACTICAL HTTP REQUESTS AND SCOPED UPLOADS DONE

[x] Completed the practical HTTP request-body, redirect/replay, and scoped
upload slice (Decisions #161–163). Replaced the limits-first public request
builder with URL-only common verbs, dynamic `request`, and optional immutable
`HttpOptions`; advanced header, buffered-body, streamed-total, and per-pull
bounds remain available without dominating ordinary calls. Added strict bytes,
text, builder, file, JSON, and ordered form content plus rank-2 scoped Stream
uploads. Text, JSON, and form supply overridable content-type defaults, query
and form pairs preserve order and duplicates, and framing headers owned by the
transport are rejected before host work. `ensureSuccess` remains explicit;
4xx/5xx responses otherwise retain ordinary response semantics.

Redirects now use the owner-approved direct `url` 2.5.8 dependency for parsing,
relative resolution, origin comparison, and UTF-8 query/form encoding while
ureq remains the sole HTTP/TLS transport. One original `Duration` deadline
covers every attempt. Standard method rewriting is explicit; replayable strict,
builder, form, JSON/text, and rewound-file bodies follow redirects when allowed,
`NoReplay` rejects body replay, and scoped streams are always one-shot.
Authorization, Cookie, and Proxy-Authorization are stripped across origins.

The synchronous upload bridge owns one joined host thread and one-slot command
channel per live upload. Each host read creates one demand through the existing
IO completion/request table; Solveig pulls at most one bounded chunk, and the VM
remains the only executor of source effects. The existing monotonic HandleId
identifies the upload and eventual worker-owned HttpBody, so no VM value, heap
reference, or response body crosses host ownership. Existing bracket,
cancellation, timeout, cleanup, and response-stream machinery closes and joins
on success, typed source or response failure, defect, cancellation, early exit,
and interrupted cleanup. A syscall already inside ureq remains bounded by the
original request deadline; no instantaneous syscall cancellation is claimed.

Proof and documentation: Added a hermetic loopback upload fixture covering
URL-only verbs; duplicate and Unicode query/form encoding; default and
overridden text/JSON/form content types; builder and incremental file bodies;
repeatable 307 and forbidden replay; cross-origin credential stripping;
managed Content-Length rejection; strict and scoped uploads; empty chunks;
typed source failure cleanup; cancellation after host demand; streamed replay
rejection; and successful requests after cleanup. Existing framing, status,
redirect, TLS, timeout, header/body-bound, binary scoped-response, and all-exit
cleanup coverage remains green. Migrated checked/inferred public API snapshots,
the scope-escape diagnostic, examples, tutorials, API-doc assertions, and the
191-source formatter corpus. The HTTP, standard-library, streaming, and
networking documentation now lead with Requests-like calls and keep resource
limits and transport details in advanced sections.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all 150 root integration tests, 191-source plus 256
generated formatter verification, 35 default LSP tests with its retained-state
stress tier ignored as designed, 41 syntax tests, and 56 VM tests with its child
fixture ignored as designed); focused HTTP integration=pass (three tests);
focused HTTP integration under GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo test
--test integration a4_http_runtime`, three tests); VM GC stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 56 passed and one fixture
ignored). Rust fmt=pass (`cargo fmt --all -- --check`); clippy=pass (`cargo
clippy --workspace --all-targets -- -D warnings`); every changed Solveig source
is formatter-idempotent, including bundled library sources checked through
`fmt --stdin`; final `git diff --check`=pass; no `.snap.new` remains. Benchmarks
were not run because this slice makes no performance claim. No commit was made.

Architecture/registry/library audit: std.http owns the Requests-like facade,
typed immutable policy, content adaptation, redirect/replay semantics, and
rank-2 scopes; solveig-vm owns the semantic host request, maintained transport,
joined upload bridge, worker routing, handles, cancellation, and heap rooting;
solveig-driver only registers primitive schemes. TYPE_REGISTRY.md records
HttpRequestBody, StreamingHttpUpload, HttpOptions, request content, response
policy, and host failures. LIBRARIES.md records `url`; Decision #163 records the
completed design and ownership. Existing Bytes, builders, Path, Json, Duration,
Stream, bracket, IO completions, worker pool, Handle table, and HttpBody remain
the only implementations of those mechanisms. No unsafe code, lint suppression,
global client or generator, duplicate timer or scheduler, async runtime,
connection pool, or second stream representation was added. The independent
callable-projection alias defect in Decision #159 remains unscheduled and its
explicit-application workarounds are preserved.

Next: Continue V3 by auditing and completing the remaining DNS, TLS, TCP, and
UDP gaps. Reuse the existing networking host machinery, typed domain values,
Duration, scoped-resource patterns, and structured concurrency; do not reopen
the completed scoped HTTP or process slices without evidence of a regression.

### 2026-09-02 — V3 SCOPED TCP, DNS, AND UDP DONE

[x] Completed the non-TLS raw-networking foundation (Decision #164). Replaced
the public compiler-shaped `Socket` surface with opaque `IpAddress`, typed
`Endpoint`, and rank-2-scoped `TcpConnection`, `TcpListener`, and `UdpSocket`
resources. `withTcpConnection` resolves hostnames and tries returned addresses
in order; listener, accepted-connection, and UDP owners all close through the
existing unconditional `bracket` path. TCP reads require a positive bound,
`sendTcpBytes` retains whole-buffer semantics, and `tcpBytes` performs exactly
one bounded read per stream demand until EOF. Raw Socket and primitive
connect/listen/accept/read/write/close operations remain package-internal.

DNS now returns every distinct system address as an opaque value, ordered IPv4
before IPv6 for the loopback bind policy. Resolver results have their own
semantic worker result rather than sharing the directory-list allocation label.
A deterministic VM unit test proves family ordering and deduplication without
depending on the host's localhost configuration; the hermetic UDP fixture also
executes public `resolveHost` directly. No resolver, pool, or scheduler was
duplicated.

Added UDP to the existing single `mio` socket event loop. Each bound datagram
entry owns FIFO read/write queues, readiness registration, cancellation, close,
and operation-specific failure. One send is one RFC 768 message. One receive
returns a complete immutable payload and typed source endpoint, including empty
messages. It allocates only the requested maximum plus one detection byte;
oversized messages are consumed and fail with `ResourceExhausted` instead of
being silently truncated. The send action carries one semantic host/port/bytes
tuple, preserving the 48-byte HeapObject layout invariant. No socket thread,
second poller, timer, async runtime, unsafe code, global state, or dependency
was added.

Proof and migration: Added a hermetic UDP golden covering direct DNS,
cancellation of a blocked receive, hostname send, source-port identity, empty
messages, oversized rejection and recovery, and one-message-per-demand
streaming. The TCP echo golden now reassembles intentionally small `tcpBytes`
chunks; existing accept cancellation, connection failure, and many-client
fixtures use the scoped API and preserve their outputs. New TCP and UDP
scope-escape diagnostics are rejected by the checker. Checked/inferred API
snapshots, stdlib practical coverage, tutorials, both shipped examples, README,
and concurrency/error/standard-library/streaming/VM docs are migrated. The new
source advances the audited Solveig formatter corpus from 191 to 192 files.
Release Radar verification exposed and fixed an older non-exhaustive `FsError`
adapter after that public error domain had grown; no filesystem behavior or API
was redesigned.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all 150 root integration tests, 192-source plus 256
generated formatter verification, 35 default LSP tests with its retained-state
stress tier ignored as designed, 41 syntax tests, and 57 VM tests with one child
fixture ignored as designed). Focused runtime, diagnostics, checker API, and
doc-comment suites pass. VM GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p
solveig-vm`, 57 passed and one fixture ignored). The TCP stream and UDP golden
both pass end-to-end under `SOLVEIG_GC_STRESS=1`, with loopback binding run
outside the filesystem sandbox. Rust fmt=pass (`cargo fmt --all -- --check`);
clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`); every
changed Solveig source is formatter-idempotent, including bundled sources
checked through `fmt --stdin`; final `git diff --check`=pass; no `.snap.new`
remains. Benchmarks were not run because this slice makes no performance claim.
No commit was made.

Architecture/registry/library audit: std.net owns public domain validation,
typed errors, hostname retry policy, demand-driven Stream adaptation, and
rank-2 resource scopes; solveig-vm owns semantic IO actions/results, heap
rooting, DNS worker execution, and the single readiness-driven TCP/UDP resource
table; solveig-driver only registers primitive schemes. TYPE_REGISTRY.md records
the address, endpoint, scoped resource, datagram, socket-entry, and pending
operation invariants; THEORY.md records RFC 768; Decision #164 records the
design and the Release Radar audit finding. Existing Port, Bytes, Stream,
bracket, RequestId/completion routing, worker pool, SocketId, and mio loop remain
the only implementations of those mechanisms. New function-name matches across
the builtin/action/socket layers are thin ownership-boundary adapters, not
duplicate algorithms. LIBRARIES.md is unchanged because no dependency was
added.

Next: Design and complete the general raw TLS transport. Specify a typed trust
and configuration surface, platform-root ownership, server-name validation,
and rank-2 composition with the existing scoped TCP connection before changing
code. Obtain owner approval before adding direct TLS dependencies. Preserve the
completed std.http HTTPS behavior and do not reopen HTTP, process, TCP, DNS, or
UDP without evidence of a regression.

### 2026-09-02 — RAW TLS DEPENDENCY APPROVAL RESOLVED

[!] Audited the current networking and HTTP TLS implementations and completed
the raw client-TLS design in Decision #165. The smallest complete slice is a
typed `std.tls` facade over an in-place upgrade of the existing scoped TCP
connection: platform trust and host-name verification by default, optional
custom PEM trust plus an explicit verified-name override, bounded reads, full
binary writes, demand-driven streaming, and the existing readiness,
cancellation, bracket, and cleanup machinery. It adds no insecure mode, TLS
server surface, second scheduler/poller/thread, ambient generator, or HTTP
change.

Implementation was initially blocked on the dependency rule. Rustls 0.23.43 and
rustls-platform-verifier 0.7.0 already exist in Cargo.lock through ureq, but
direct solveig-vm ownership and a root Rustls development dependency for the
hermetic server fixture are not listed in LIBRARIES.md. Rustls requires
`Arc<ClientConfig>`/`Arc<ServerConfig>`, which also needs a narrow exception to
CODE_GUIDE.md. No Cargo or implementation files were changed while this
question was open.

[x] The owner approved both exact dependencies, the root Rustls development
dependency, and the narrow Rustls-boundary Arc exception. Implementation has
resumed under Decision #165.

Next: Implement and validate Decision #165. Preserve all completed HTTP and TCP
behavior.

### 2026-09-04 — V3 RAW TLS CLIENT AND PRACTICAL LIBRARY DONE

[x] Completed the general raw client-TLS transport specified by Decision #165.
Added `std.tls` with closed `TlsTrust`, opaque immutable `TlsOptions`, and
rank-2-scoped `TlsConnection scope` types. `withTlsConnection` is the concise
ordinary path: it resolves and connects through `std.net`, verifies the host
name with operating-system trust, and closes unconditionally. The explicit
options path supports a verified server-name override and caller-supplied PEM
roots for private PKI and hermetic tests. Custom roots replace platform trust;
neither path disables certificate-chain or name verification. Binary-safe
whole writes, positive bounded reads, and the demand-driven `tlsBytes` stream
reuse `Bytes`, `Stream`, `NetError`, `HostError`, and the shared rank-2 bracket
machinery. No insecure mode, global client configuration, or TLS server API was
added; `std.http` remains the high-level Requests-like web client.

The VM adds one semantic `StartTlsClient` action and installs a uniquely owned
Rustls client session beside an idle connected TCP stream without changing its
`SocketId`. Handshake, record IO, FIFO plaintext requests, cancellation, and
close-notify run on the existing single `mio` socket thread and completion
table. Rustls plaintext buffering is capped at 64 KiB. A public write completes
only after all plaintext is accepted and encrypted output is flushed. A peer
`close_notify` produces stream EOF; an unannounced transport EOF is a typed TLS
protocol failure. Cancelling a handshake closes the socket, while cancelling a
blocked application read or write removes only that operation so the connection
can be reused. The connection-local TLS state is boxed solely to avoid inflating
every non-TLS socket-table entry; ownership remains unique.

Proof and documentation: Added a hermetic loopback Rustls server with a
checked-in, time-valid certificate. Its six client scenarios cover custom trust
and name override, partial binary reads, hostname rejection, invalid trust
configuration before TLS IO, cancellation and reuse after a blocked read,
truncated TLS rejection, invalid chunk recovery, and clean scoped
`close_notify`. The fixture passes again under VM GC stress. Added direct unit
coverage for invalid names and empty PEM roots, a TLS scope-escape diagnostic,
checked/inferred public API snapshots, and API-documentation assertions. README,
the networking tutorial, and standard-library, streaming, concurrency, and VM
guides now distinguish convenient HTTP from raw TLS and document verification,
framing, bounds, cancellation, and cleanup. The audited formatter corpus moves
from 192 to 193 Solveig sources.

Suites: build=pass (`cargo build --workspace`); tests=pass (`cargo test
--workspace`, including all 151 root integration tests, 193-source plus 256
generated formatter verification, 35 default LSP tests with its retained-state
stress tier ignored as designed, 41 syntax tests, and 59 VM tests with one child
fixture ignored as designed). Focused TLS integration=pass; focused TLS
integration under GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo test --test
integration a5_tls_runtime`). VM GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo
test -p solveig-vm`, 59 passed and one fixture ignored). Rust fmt=pass (`cargo
fmt --all -- --check`); clippy=pass (`cargo clippy --workspace --all-targets --
-D warnings`); every changed Solveig source is formatter-idempotent, including
bundled sources checked through `fmt --stdin`; final `git diff --check`=pass;
no `.snap.new` remains. Benchmarks were not run because this slice makes no
performance claim. No commit was made.

Architecture/registry/library audit: `std.tls` owns public trust policy,
configuration, typed errors, stream adaptation, and rank-2 ownership;
solveig-vm owns the semantic IO action, Rustls state, readiness driving,
cancellation, completion, and cleanup; solveig-driver only registers the
primitive scheme. TYPE_REGISTRY.md records the trust, options, scoped
connection, public and host failure, optional socket TLS state, and finite
buffer invariants. THEORY.md retains RFC 8446 and assigns protocol cryptography
to maintained host libraries. LIBRARIES.md and Decision #165 record the
owner-approved direct Rustls/platform-verifier dependencies and the narrow
Rustls-boundary `Arc<ClientConfig>`/`Arc<ServerConfig>` exception. Existing
Port, Bytes, Stream, bracket, SocketId, request/completion routing, poller,
socket thread, HTTP client, timers, and scheduler remain their sole
implementations. No async runtime, unsafe code, global state, duplicate timer,
poller, scheduler, or stream representation was added.

Next: V3's practical library is complete. Start V4's complete migration,
documentation, and phase gate with the repository-wide public API audit: explain
every remaining Prelude/std export and identify every obsolete, duplicated,
partial, or representation-leaking API superseded by V1–V3 before changing or
removing it. Preserve all completed filesystem, process, time/randomness,
concurrency/testing, parser/JSON, HTTP, DNS/TCP/UDP, and TLS behavior unless the
audit provides concrete regression evidence.

### 2026-09-04 — V4 PUBLIC API AUDIT IN PROGRESS

[~] Inventoried every explicit Prelude and `std` export in
API_AUDIT_V4.md and classified the intended final vocabulary, low-level
extension points, duplicates, and representation leaks. The first coherent
cleanup is the JSON domain boundary: close the `JsonNumber` and `JsonLimits`
constructors, add named immutable configuration and limit-aware number
validation, and migrate all callers without changing codec behavior or golden
output. The audit separately schedules the duplicated `std.io` whole-file
compatibility surface, non-core `prelude.prim` host plumbing, and six
sentinel-oriented public byte scanners; they are not being mixed into the JSON
slice.

Tutorial acceptance is strengthened for V4: concurrency and networking are
written for a working programmer or CS student familiar with functions and
types but not assumed to know Solveig scheduling, structured cancellation,
backpressure, TCP framing, TLS verification, or HTTP failure boundaries. Every
runnable claim must match a hermetic project or fixture. Existing completed
runtime behavior remains unchanged.

### 2026-09-05 — V4 PUBLIC API MIGRATION AND PHASE V DONE

Did: Completed the repository-wide Prelude and standard-library audit in
API_AUDIT_V4.md and resolved every ordered finding as one coherent public API
migration. `JsonNumber` and `JsonLimits` are opaque invariant-bearing values;
callers use validated number construction and named immutable limit
transformations. Whole-file operations now have one typed home in `std.fs`,
using `Path` and `FsError`, while `std.io` retains only the deliberate low-level
handle surface. Applications, examples, fixtures, documentation, snapshots,
and editor expectations were migrated without retaining a compatibility API.

Compiler-known host plumbing is now split by ownership. Scalar/text, generic
effect, and console primitives needed by Prelude remain in `prelude.prim`;
filesystem, process, concurrency, time, randomness, networking, TLS, and HTTP
primitives plus raw `Socket` and `ChildProcess` identities live in the
package-private, empty-export `std.prim`. The resolver seeds both compiler
modules through one partitioned path and the driver keeps the same builtin IDs
and VM behavior. Negative diagnostics prove that `Socket` is absent from
Prelude and that applications cannot import private `std.prim` operations. The
LSP synthetic-library fixture copies the real module, and syntax coverage
checks the non-empty Prelude bridge and empty external std primitive surface.

The six sentinel-oriented byte scanners are package-internal implementation
details. Public tests exercise their behavior through JSON and strict/scoped
filesystem decoding, including split multibyte UTF-8 and invalid trailing
input. Obsolete scanner microbenchmarks were removed; benchmarks were not run
because this migration makes no performance claim and the owner requested
selective benchmark execution. No dependency, duplicate timer, scheduler,
poller, global generator, resource representation, unsafe code, or lint
suppression was added.

Teaching material: Reworked the IO/filesystem, concurrency, networking/HTTP,
and parser/JSON tutorial chapters so every API and failure statement matches
the shipped implementation. The concurrency chapter teaches the one-scheduler-
thread green-thread model, structure, ordering, backpressure, interruption,
cleanup, timeouts, and deadlock. The networking chapter builds the stack from
HTTP through TLS and TCP, presents the Requests-like URL-only HTTP path before
advanced policy, and explains transport versus status failures, response
ownership, replay, framing, verification, UDP semantics, and hermetic local
testing. All four tutorial projects compile and run in the integration suite.
Reference guides were aligned with the final channel-close, task-finalization,
filesystem, primitive-visibility, scanner, HTTP-limit, and TLS semantics.
Decision #166 and TYPE_REGISTRY.md record the final ownership and abstraction
boundaries.

Suites: build=pass (`cargo build --workspace`); tests=pass on the exact final
tree (`cargo test --workspace`, including all 151 root integration tests, all
four tutorial projects, 194-source plus 256-generated formatter verification,
35 default LSP tests with one retained-state stress tier ignored as designed,
41 syntax tests, and 59 VM tests with one child fixture ignored as designed).
VM GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 59 passed,
one child fixture ignored). Rust fmt=pass (`cargo fmt --all -- --check`);
clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`); Solveig
formatter round-trip/idempotence=pass through the complete corpus and generated
program gate; `git diff --check`=pass; no `.snap.new` exists. No commit was
made.

Architecture/registry/library audit: clean. `std` remains the typed policy and
resource-lifetime owner; solveig-driver only assigns compiler-known schemes and
module identities; solveig-resolve enforces package visibility and abstraction;
the existing VM remains the sole implementation of host actions and resources.
API_AUDIT_V4.md is closed, Decision #166 is final, TYPE_REGISTRY.md names the
opaque JSON policies and package-private host resources, and LIBRARIES.md is
unchanged because this phase adds no dependency.

Next: Every active planned phase is complete. There is no unchecked active
implementation task. Owner selection is required before more work: either
reactivate the deferred Phase N REPL at N1 (evaluation model), or promote one
specific remaining Backlog item. If promoting from the Backlog, the existing
recommended candidate is to profile implicit-library checking, whole-program
merge/lowering, and cache invalidation before choosing any compiler caching or
incremental framework.

### 2026-09-06 — EXCEPTIONAL TUTORIAL FOLLOW-UP DONE

Did: Re-audited the tutorial as one course for both a first-time Solveig reader
and an experienced programmer. Every chapter was read against the shipped
compiler, VM, Prelude, and standard-library implementation. Corrected the
false lazy-`let` statement: bytecode lowering evaluates and stores a reached
right-hand side before the body. Corrected `finally` to cover success, typed
failure, defects, and interruption, including cleanup-failure precedence.
Expanded the early chapters with the compilation model, pure/effect boundary,
strict evaluation, algebraic-data evolution, layered error design, and a
practical persistent-collection selection guide backed by a runnable ordered
route-count example.

The IO chapter now teaches the actual environment/dotenv contract, typed clock
domains and unit conversions, monotonic measurement, deterministic immutable
`StdGen` state, separate cryptographic host randomness, direct-argument child
processes, binary output, bounded capture, timeouts, scoped pipes, concurrent
stdout/stderr draining, cancellation, termination, and unconditional child
reaping. The concurrency chapter retains the exact one-scheduler-thread green-
thread model and adds a hermetic channel-barrier example that cannot complete
under sequential traversal, proving real worker overlap without a stopwatch.
It connects bounded mapping, ordering, backpressure, failure, cancellation,
deadlock, and measurement to backend fan-out and independent IO jobs.

The networking chapter keeps the Requests-like `get url` path primary and
explains advanced limits only as application trust/storage policy. Its local
client now adds an encoded query and `Accept` header, checks status, and directly
decodes JSON into the domain value. The chapter covers typed JSON POST bodies,
PUT/PATCH/DELETE/HEAD selection, authentication, pagination termination,
finite status-aware retry, rate limiting, bounded concurrent fan-out, streamed
file downloads and partial-file policy, redirects and body replay, TCP framing,
verified TLS, loopback listeners, and UDP semantics. It states explicitly that
Solveig has no high-level HTTP server framework and does not present the fixed
TCP fixture as production server code. Parser/JSON teaching remains aligned
with `ParseReply`, explicit limits, exact numbers, direct record decoding,
validation paths, and symmetric encoding.

Added the runnable `tutorial_checks` package: deterministic example assertions,
500 explicitly seeded generated invoice-line cases, stable failure reporting,
and nonzero failure exit. Expanded `language_tour` with persistent ordered map
use, upgraded `concurrent_jobs` with the overlap proof, kept file code concise
with readable `$` pipelines, and upgraded `local_http` from raw response text to
status-checked JSON decoding. The integration harness now executes five copied,
hermetic tutorial packages and verifies their exact output/files. Every changed
Solveig source was formatted in place and then passed `solveig fmt --check`.
Relative tutorial links were checked and all resolve.

Evidence: focused tutorial suite=pass (`cargo test --test integration
tutorial_examples -- --nocapture`, 5 passed); build=pass (`cargo build
--workspace`); full tests=pass on the exact final code/docs tree (`cargo test
--workspace`, including 152 root integration tests, all five tutorial projects,
repository plus generated formatter verification, 36 LSP tests with one stress
tier ignored as designed, 41 syntax tests, and 59 VM tests with one child
fixture ignored as designed); Rust fmt=pass (`cargo fmt --all -- --check`);
clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`); final
`git diff --check`=pass; no `.snap.new` exists. VM GC stress was not run because
this follow-up changes documentation, tutorial programs, and their integration
expectations only—no VM, heap, lowering, scheduler, or runtime behavior.
Benchmarks were not run because no performance claim is made. No commit was
made.

Architecture/registry/library audit: Decision #167 records the executable,
layered teaching policy and the deliberate HTTP-server limitation.
TYPE_REGISTRY.md is unchanged because no public or internal type was added or
changed. LIBRARIES.md is unchanged because no dependency was added. The
existing std/runtime/domain/error/structured-concurrency implementations remain
the sole mechanisms; the tutorial adds no timer, scheduler, worker pool, global
generator, transport, or server abstraction.

Next: Every active planned phase remains complete. Owner selection is required
before more implementation work: either reactivate deferred Phase N at N1 to
design the REPL evaluation model, or promote one specific Backlog item. The
existing recommended Backlog candidate remains profiling implicit-library
checking, whole-program merge/lowering, and cache invalidation before selecting
any compiler caching or incremental framework.

### 2026-09-09 — FORMATTER QUALITY FOLLOW-UP DONE

Did: Replaced the formatter's generic source-depth indentation compression with
structural CST-directed layouts. Mandatory four-space hierarchy is now
preserved at every width, including layout-sensitive `do` code. Module
selections and long typeclass contexts use aligned vertical delimiters; data
constructors, long function heads, lambdas, and instance-method equations break
at semantic argument boundaries; ordinary operator chains use leading
operators while `$` remains trailing; multiline `if` aligns `then` and `else`;
`= do`, `<- do`, and `=> do` stay connected; and `case` initializers break below
`=`. Function heads are measured independently from bodies, and the formatter
continues to preserve source operators, grouping, and association rather than
performing semantic refactors.

Strengthened verification from the original single-width corpus gate to exact
AST, comment, and idempotence checks at 40, 80, and 100 columns over all 194
audited repository sources and 256 generated nested programs. Breakable-line
width is enforced at 80 and 100 columns; 40 columns deliberately stress-tests
semantic indentation, permitting an indivisible continuation to exceed the
target instead of erasing required hierarchy. Added 33 focused layout tests and
updated the formatter snapshots. The user guide documents the resulting
Fourmolu-inspired, diff-friendly policy and its precise width contract.

Ran the completed formatter over Prelude, the entire standard library, every
example, all runnable golden fixtures, and all five tutorial projects. Each
tree then passed an independent `solveig fmt --check`. Editor tests whose
source coordinates or displayed source signatures moved under canonical
formatting were migrated to the new text while retaining their semantic type,
navigation, and token assertions.

Evidence: build=pass (`cargo build --workspace`); full tests=pass on the exact
final tree (`cargo test --workspace`, including 152 root integration tests, all
five tutorial projects, 33 focused formatter tests, 194-source plus
256-generated formatter verification, 35 default LSP tests with one retained-
state stress tier ignored as designed, 41 syntax tests, and 59 VM tests with one
child fixture ignored as designed); Rust fmt=pass (`cargo fmt --all --
--check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); independent Solveig format checks=pass for Prelude, std, examples,
runnable fixtures, and tutorial projects; `git diff --check`=pass; no
`.snap.new` exists. VM GC stress was not run because this follow-up changes only
the formatter, stored source layout, documentation, snapshots, and
source-location expectations—no VM, heap, lowering, scheduler, or runtime
behavior. Benchmarks were not run because no performance claim is made. No
commit was made.

Architecture/registry/library audit: Decision #168 records the structural
layout and width policy. `solveig-fmt` remains the sole CST-to-document and
rendering owner; parser, compiler, standard-library semantics, and runtime
ownership are unchanged. TYPE_REGISTRY.md and LIBRARIES.md are unchanged
because no public or internal Solveig type and no dependency was added or
changed.

Next: Every active planned phase remains complete. Owner selection is required
before more implementation work: either reactivate deferred Phase N at N1 to
design the REPL evaluation model, or promote one specific Backlog item. The
existing recommended Backlog candidate remains profiling implicit-library
checking, whole-program merge/lowering, and cache invalidation before selecting
any compiler caching or incremental framework.

### 2026-09-11 — IDE COMPLETION AND HOLE CORRECTNESS FOLLOW-UP DONE

Did: Made completion follow the namespace and scope at the cursor. The existing
CST position index now distinguishes ordinary expression completion from exact
`import`, `export`, `private`, and `reexport` selections. `std.` steps through
module paths; import and re-export parentheses use only the target module's
package-visible API; local visibility parentheses use only legal current-module
entities; already selected entities are omitted. Menus follow resolver grammar
by offering a data type instead of its constructors and a class instead of its
methods. Partly typed, temporarily unresolved selections fall back to parsed
declarations and surface APIs, retaining useful completion without a second
parse. Typed metadata enriches items when available. Local binder visibility
now includes the cursor immediately after a typed prefix, fixing `add x1 = x`.
The LSP advertises `.`, `(`, and `,` completion triggers and remains a protocol
adapter.

Made typed-hole fills conservative and coherent. An unresolved expected result
produces no speculative actions. Explicit polymorphic quantifiers are matched
once and the resulting substitution is shared by the result and all arguments;
unbound argument quantifiers and unproved predicates are rejected. `HoleInfo`
now carries the exact unqualified constructor IDs source may name, derived from
local constructors and each imported typed API's unqualified projection rather
than the checker's broader instance-support table. Consequently opaque or
qualified-only constructors cannot leak into generated source, while explicitly
opened constructors remain available. Regressions cover ordinary functions,
instance methods, coherent rank-2 application, unconstrained holes, opaque and
open constructors, module path steps, partial selections, duplicate suppression,
visibility projections, legal entity ownership, and the LSP adapter. Every
offered polymorphic fill exercised by the regression rechecks successfully.

Updated `docs/lsp.md` with the expression/header completion model, selection
grammar, mid-edit fallback, trigger behavior, and the deliberately conservative
typed-hole contract.

Evidence: focused completion=pass (`cargo test --test integration
completion_api:: -- --nocapture`, 9 passed); focused typed holes=pass (`cargo
test --test integration code_actions_api::typed_hole_actions -- --nocapture`,
6 passed); focused LSP completion=pass (`cargo test -p solveig-lsp
text_document_completion -- --nocapture`, 2 passed); build=pass on the exact
final tree (`cargo build --workspace`); full tests=pass on the exact final tree
(`cargo test --workspace`, including 160 root integration tests, 36 active LSP
tests plus its isolated environment test with one endurance tier ignored as
designed, 36 checker tests, 33 formatter tests, 41 syntax tests, and 59 active VM
tests with one child fixture ignored as designed); Rust fmt=pass (`cargo fmt
--all -- --check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); final `git diff --check`=pass; no `.snap.new` exists. VM GC stress
was not run because this follow-up changes checker/editor suggestion facts and
protocol capabilities only—no VM, heap, lowering, scheduler, or runtime
behavior. The 1,000-edit LSP endurance tier was not run because retained LSP
state, compilation snapshots, and cache ownership are unchanged. Benchmarks
were not run because no performance claim is made. No commit was made.

Architecture/registry/library audit: Decision #169 records the CST-directed
completion projections and proof-oriented hole policy. `solveig-ide` owns all
protocol-independent completion behavior, `solveig-check` owns typed-hole facts
and candidate proof, the driver only assembles imported visibility facts, and
`solveig-lsp` only advertises triggers and maps DTOs. `TYPE_REGISTRY.md` records
`CompletionContext`, the extended `HoleInfo`, and the distinct
`TypeCheckEnv`/`ModuleTables` constructor-visibility fact. `LIBRARIES.md` is
unchanged because no dependency was added. No parser, resolver rule, duplicate
position path, retained cache, global state, or runtime mechanism was added.

Next: Every active planned phase remains complete. Owner selection is required
before more implementation work: either reactivate deferred Phase N at N1 to
design the REPL evaluation model, or promote one specific Backlog item. The
existing recommended Backlog candidate remains profiling implicit-library
checking, whole-program merge/lowering, and cache invalidation before selecting
any compiler caching or incremental framework.

### 2026-09-18 — PUBLIC `IOError` VOCABULARY DONE

Did: Completed the owner-selected breaking rename of the low-level typed I/O
failure from `HostError`/`HostErrorKind` to the familiar
`IOError`/`IOErrorKind`. `Task a` is now visibly and actually
`IO IOError a`; its accessors are `ioErrorKind`, `ioErrorOperation`, and
`ioErrorMessage`. The stable cross-platform cause, primitive operation, and
diagnostic platform-message representation are unchanged. No compatibility
alias remains.

Migrated every public domain wrapper and conversion consistently:
`FsIOError`, `ProcessIOError`, `NetIOError`, `HttpIOError`, `EnvIOError`,
`TlsIOError`, `SecureRandomIOError`, and `concurrentIOError`. Prelude, std,
examples, tutorial projects, fixtures, benchmarks, generated API snapshots,
editor expectations, and reference documentation use the new vocabulary.
Compiler-known type and constructor names, runtime constructor roles, builtin
schemes, and VM allocation/classification helpers were renamed without changing
tags, fields, portable categories, host operation routing, or error behavior.

Inference remains canonical and honest: an unannotated
`main = printLine "ok"` quick fix inserts `main : IO IOError ()`. The IDE does
not reverse-expand arbitrary transparent aliases or special-case `Task`; such
reconstruction would be ambiguous for structurally identical aliases. A new
diagnostic fixture proves that the obsolete `HostError` name is out of scope,
and the inferred-signature regression applies the generated annotation and
rechecks it successfully.

Evidence: focused inferred-signature regression=pass; four diagnostic golden
shards=pass; build=pass (`cargo build --workspace`); full tests=pass on the
exact final implementation tree (`cargo test --workspace`, including all 161
root integration tests, five tutorial projects, repository/generated formatter
verification, 36 active LSP tests plus its isolated environment test with one
endurance tier ignored as designed, 41 syntax tests, and 59 active VM tests with
one child fixture ignored as designed). VM GC stress=pass
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, 59 passed and one child fixture
ignored). Rust fmt=pass (`cargo fmt --all -- --check`); clippy=pass
(`cargo clippy --workspace --all-targets -- -D warnings`); every changed
Solveig source passes the Solveig formatter, with bundled Prelude/std sources
verified through `fmt --stdin`; final `git diff --check`=pass; no `.snap.new`
files remain. Benchmarks were not run because this migration makes no
performance claim. No commit was made.

Architecture/registry/library audit: Decision #170 records the public naming
policy and the deliberate rejection of ambiguous reverse alias selection.
TYPE_REGISTRY.md records `IOError`/`IOErrorKind` as the one low-level Prelude
failure boundary. Prelude owns the public type and alias; std owns richer domain
wrappers; solveig-ast owns compiler-known identity and constructor roles; the
driver only assigns primitive schemes; and solveig-vm remains the sole owner of
I/O failure classification and allocation. No type representation, algorithm,
runtime channel, timer, scheduler, worker, dependency, global state, or unsafe
code was added. LIBRARIES.md is unchanged.

Next: Every active planned phase remains complete. Owner selection is required
before more implementation work: either reactivate deferred Phase N at N1 to
design the REPL evaluation model, or promote one specific Backlog item. The
existing recommended Backlog candidate remains profiling implicit-library
checking, whole-program merge/lowering, and cache invalidation before selecting
any compiler caching or incremental framework.

### 2026-09-22 — V3 NUMERIC FOUNDATION DONE

Did: Completed the owner-selected arithmetic and mathematics foundation without
adding arbitrary-precision floating point. `Int` remains signed 64-bit and now
raises the catchable `IntegerOverflow` defect for overflowing addition,
subtraction, multiplication, negation, absolute value, division, and
non-negative integral power. Ordinary `div`/`mod` use floor semantics;
`quot`/`rem` preserve truncation toward zero. The deterministic `Hashable`
mixer keeps its required modular behavior behind one package-internal
`intMixHash` primitive, so user arithmetic does not silently wrap.

Added the language type `BigInt`, backed by `num-bigint` in the VM. Exact source
digits survive syntax, checked terms, IR, closure IR, and bytecode through a
dedicated constant pool and are parsed once when bytecode is built. A Copy
`BigIntRef` keeps `Value` and `HeapObject` compact while nursery/old
`BigIntStore`s participate in promotion and reclamation. Display, equality,
ordering, hashing, arithmetic, both division families, power, small literal
patterns, decimal parsing, radix-2-through-36 parsing/rendering, checked
narrowing, and explicit Float conversion are implemented. Temporary roots
protect BigInts across wrapper allocation.

Made whole-number literals contextual without adding general coercions or broad
constraint defaulting. Concrete `Int`, `BigInt`, and `Float` expectations are
honored directly. Unresolved numeric applications default ordinary whole
literals to `Int`, out-of-range literals to `BigInt`, and fractional literals
to `Float`; unrelated ambiguous constraints remain errors. This also applies
before solving constraints in explicitly typed definitions, so an expression
such as `div 1 0` chooses `Int` and reaches the intended runtime defect.
Checked patterns carry the context-specialized literal into exhaustiveness
checking rather than maintaining a second pattern interpretation.

Expanded Prelude `Num` with `abs`, `signum`, and non-negative `powNat`; added
`Integral`, `%`, `^`, `**`, and complete Int/BigInt/Float instances. Added
`std.bigint` for safe conversions, exact parsing, and radix rendering, plus
`std.math` for constants, roots, powers, exponentials, logarithms,
trigonometric/hyperbolic functions, rounding, classification, angle conversion,
safe truncating conversions, and absolute/relative approximate comparison.
Elementary Float functions use `libm`; Float remains IEEE binary64 with
`PartialOrd` rather than `Ord` and has no `Hashable` instance.

Updated the tutorial, Prelude/std/error/VM references, executable language tour,
API snapshots, formatter corpus count, defect exhaustiveness fixtures, and
JSON-number documentation. The hermetic numeric golden covers contextual
selection, exact large literals, small BigInt patterns, both signed division
families, radices, safe conversions, IEEE NaN/infinity/finite classification,
and math helpers. A separate runtime fixture proves checked surface overflow.
No scheduler, timer, generator, global mutable state, host effect, or duplicate
numeric implementation was introduced.

Evidence: build=pass (`cargo build --workspace`); full tests=pass on the exact
final implementation tree (`cargo test --workspace`, including 162 root
integration tests, 36 checker tests, 33 formatter tests, 197-source plus
256-generated formatter verification, 36 active LSP tests with one endurance
tier ignored as designed, 41 syntax tests, and 59 active VM tests with one
child fixture ignored as designed); Rust fmt=pass (`cargo fmt --all --
--check`); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`). VM GC stress=pass (`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`,
59 passed and one child fixture ignored); the end-to-end BigInt fixture also
passes with `SOLVEIG_GC_STRESS=1`. Every changed Solveig source is byte-identical
to `solveig fmt --stdin`; final `git diff --check`=pass; no `.snap.new` exists.
Benchmarks were not run because this slice makes no performance claim. No commit
was made.

Architecture/registry/library audit: Decision #171 records checked Int,
contextual literals, the package-internal modular hash boundary, BigInt storage,
and Float math policy. `solveig-check` remains the sole contextual literal and
pattern-specialization owner; `solveig-lower` only transports exact constants;
`solveig-vm` owns representation and primitive arithmetic/math; Prelude and std
own public typeclass and domain policy. TYPE_REGISTRY.md records exact literal
digits, `NumericDefault`, `PatternCheckResult`, BigInt program pools/storage,
and the extended runtime defect classification. LIBRARIES.md records
`num-bigint`, `num-integer`, `num-traits`, and `libm` at the VM boundary.

Next: Every active planned phase remains complete. Owner selection is required
before more implementation work: either reactivate deferred Phase N at N1 to
design the REPL evaluation model, or promote one specific Backlog item. The
existing recommended Backlog candidate remains profiling implicit-library
checking, whole-program merge/lowering, and cache invalidation before selecting
any compiler caching or incremental framework.

### 2026-09-23 — DETERMINISTIC SPHERE RAY TRACER EXAMPLE DONE

Did: Completed the owner-selected ray-tracing example as a self-contained
`examples/ray_tracer` package. The Solveig program defines application-local
vector, ray, sphere, hit, and camera types; casts pinhole-camera rays through a
128-by-72 image; selects the nearest positive sphere intersection; and renders
three colored spheres plus a ground sphere with diffuse directional lighting,
hard secondary-ray shadows, a sky gradient, and gamma-corrected color output.

The renderer uses the completed numeric foundation directly: Float arithmetic,
`std.math.sqrt`, explicit `Int`/`Float` conversion, and safe channel narrowing.
It constructs the ASCII `P3` PPM in linear time with `TextBuilder`, then writes
it through scoped `withFile`. Every run replaces the same
`output/scene.ppm`, and the output directory ignores generated artifacts. The
example remains deliberately sequential because the current green-thread VM
does not execute CPU-bound work on multiple OS threads.

Added a teaching README that explains the camera, intersection, visibility,
lighting, shadow, sky, gamma, PPM, resource-scope, and concurrency choices, plus
practical run and conversion commands. Added a hermetic integration regression
that copies the example into a temporary project, runs it offline, validates
the PPM header and exact 27,648-channel payload, and pins representative sky,
sphere, and ground pixels. The example source is part of the repository-wide
formatter corpus.

Evidence: focused render regression=pass (`cargo test --test integration
ray_tracer_example_writes_a_deterministic_ppm_scene -- --nocapture`); direct
verified run=pass (`target/debug/solveig --verify-core --project-root
examples/ray_tracer`); build=pass (`cargo build --workspace`); full tests=pass
on the exact final implementation tree (`cargo test --workspace`, including
all 163 root integration tests, 36 checker tests, 33 formatter tests,
198-source plus 256-generated formatter verification, 36 active LSP tests plus
its isolated environment test with one endurance tier ignored as designed, 41
syntax tests, and 59 active VM tests with one child fixture ignored as
designed); clippy=pass (`cargo clippy --workspace --all-targets -- -D
warnings`); Rust fmt=pass (`cargo fmt --all -- --check`); Solveig fmt=pass
(`target/debug/solveig fmt --check --project-root examples/ray_tracer`); final
`git diff --check`=pass; no `.snap.new` exists. VM GC stress was not run because
this slice changes no VM, heap, lowering, scheduler, or runtime behavior.
Benchmarks were not run because no performance claim is made. No commit was
made.

Architecture/registry/library audit: Decision #172 records the deterministic
PPM surface and the deliberate sequential execution policy. All new data types
are local to the example program, so they add no compiler/runtime/public-library
representation and TYPE_REGISTRY.md remains unchanged. No dependency was added,
so LIBRARIES.md remains unchanged. Existing `std.math`, `std.text`, and
`std.io` boundaries own every reused operation; no duplicate image runtime,
scheduler, timer, global state, or host effect was introduced.

Next: Every active planned phase remains complete. Owner selection is required
before more implementation work: either reactivate deferred Phase N at N1 to
design the REPL evaluation model, or promote one specific Backlog item. The
existing recommended Backlog candidate remains profiling implicit-library
checking, whole-program merge/lowering, and cache invalidation before selecting
any compiler caching or incremental framework.

### 2026-09-24 — BOUNDED SOFT-SHADOW RAY TRACER DONE

Did: Diagnosed the 512-by-512 `HeapExhausted` report as deterministic retained
application data rather than a collector leak. The whole-image renderer kept
roughly fifteen builder/string objects per pixel—about 3.9 million objects
before `buildText` added temporary chunk-list spines—against the VM's
4,194,304-live-object default. The unmodified collector performed its required
full collection, found the image tree still reachable, and correctly raised the
defect. Raising the limit to 8,388,608 confirmed capacity but was rejected as
the application fix.

Reworked the example into a bounded scanline pipeline. One scoped output handle
uses 64 KiB block buffering; the header is written once; each row gets one
`TextBuilder`, is packed and written, and becomes collectable before the next
row. Live output representation now scales with width rather than total image
area. Camera aspect ratio derives from the dimensions, zero-vector
normalization is total, shadow visibility uses the shared quadratic calculation
but returns at the first blocker without constructing a full hit, and recursive
tracing reuses decomposed world data rather than rebuilding it at every bounce.

Expanded the deterministic scene to 512 by 512 with explicit materials and a
colored finite-area light. Four fixed stratified light samples provide soft
shadows, Lambertian diffuse response, distance attenuation, and bounded
specular highlights. Materials independently control albedo, reflection, and
specular strength. Epsilon-offset mirror rays trace at most two bounces. The
teaching README now explains the bounded-memory architecture, light transport,
reflection math, quality/cost controls, determinism, and why CPU green threads
remain inappropriate for this renderer.

Evidence: the focused capacity regression passes after explicitly removing
`SOLVEIG_HEAP_LIMIT`, `SOLVEIG_GC_STRESS`, and `SOLVEIG_GC_THRESHOLD` from the
child process (`cargo test --test integration
ray_tracer_streams_a_deterministic_512_square_scene_with_the_default_heap --
--nocapture`, 1 passed in 52.58 seconds). It validates the 786,432-channel PPM
payload and representative sky, lit sphere, reflected/shadowed surface, and
ground pixels. Direct verified 512-by-512 rendering also passes. Build=pass
(`cargo build --workspace`); full tests=pass on the exact final implementation
tree (`cargo test --workspace`, including all 163 root integration tests, 36
checker tests, 33 formatter tests, 198-source plus 256-generated formatter
verification, 36 active LSP tests plus its isolated environment test with one
endurance tier ignored as designed, 41 syntax tests, and 59 active VM tests with
one child fixture ignored as designed); clippy=pass (`cargo clippy --workspace
--all-targets -- -D warnings`); Rust fmt=pass (`cargo fmt --all -- --check`);
Solveig fmt=pass (`target/debug/solveig fmt --check --project-root
examples/ray_tracer`); final `git diff --check`=pass; no `.snap.new` exists. VM
GC stress was not run because the follow-up changes only an application example
and its test/documentation—no VM, heap, lowering, scheduler, or runtime
behavior. Benchmarks were not run because no performance claim is made. No
commit was made.

Architecture/registry/library audit: Decision #173 records the scanline
retention boundary and finite deterministic light transport. All new or changed
types remain application-local, so TYPE_REGISTRY.md is unchanged. No dependency
was added, so LIBRARIES.md is unchanged. Existing `std.math`, `std.text`, and
`std.io` remain the sole owners of math, text construction, buffering, and
scoped output; no duplicate image runtime, scheduler, timer, generator, global
mutable state, or host effect was introduced.

Next: Every active planned phase remains complete. Owner selection is required
before more implementation work: either reactivate deferred Phase N at N1 to
design the REPL evaluation model, or promote one specific Backlog item. The
existing recommended Backlog candidate remains profiling implicit-library
checking, whole-program merge/lowering, and cache invalidation before selecting
any compiler caching or incremental framework.

### 2026-11-10 — APPLICATION-LED DOCUMENTATION CURRICULUM DONE

Did: Rebuilt the repository's learning architecture after owner review and
approval. The root README is now a concise product landing page: it runs the
real Log Audit application, shows one representative pure/effect boundary,
routes readers to credible applications and documentation layers, and states
the current package, REPL, tuple, HTTP-server, and TLS-server boundaries without
duplicating the tutorial.

Added `docs/README.md` as the documentation map for learning material,
practical guides, API reference, and implementation records. Reframed the core
tutorial as two application arcs. Log Audit now teaches the development loop,
pure transformations, algebraic domain modeling, typed IO/resource ownership,
modules, and testing. Release Radar then teaches bounded JSON decoding,
requests-style HTTP, authentication/status/rate-limit policy, loopback testing,
bounded concurrency, configuration, ETag caching, CLI operation, formatting,
and editor use. Existing chapter paths remain stable, while titles and the
tutorial index present the new pedagogical order. Every chapter now has a real
application need, exact checked-source links, an intentional error or
diagnostic, a runnable checkpoint, exercises, and a recap.

Added five in-depth checked-source workshops: Log Audit's manual bounded worker
pool and liveness proof; Scry's tokenization, S-expression/domain parsing,
freshening, unification, search, and REPL boundary; TCP framing, UDP semantics,
rank-2 socket ownership, and hermetic loopback testing; strict stream demand,
chunk/total/retention bounds, binary-safe direct child execution, concurrent
stdout/stderr draining, bounded stdin, timeout, termination, and reaping; and
the ray tracer's geometry, intersections, finite light sampling, soft shadows,
bounded reflections, scanline retention, and single-threaded CPU execution
model.

Retired the five documentation-only miniature packages (`language_tour`,
`file_summary`, `concurrent_jobs`, `local_http`, and `tutorial_checks`)
after removing every live documentation reference. Replaced their integration
test with canonical application coverage: Log Audit's exact report and Release
Radar's fully hermetic forty-repository run, including one start and completion
per repository and the bounded four-worker summary. Updated the IO guide to
route to the canonical course and process workshop. Corrected the learning
material to distinguish checked signed 64-bit `Int` from arbitrary-precision
`BigInt`; no hypothetical numeric, record, web-server, package-manager, or
runtime capability is taught.

Evidence: focused canonical tutorial coverage=pass (`cargo test --test
integration tutorial_examples -- --nocapture`, 2 passed); build=pass (`cargo
build --workspace`); full tests=pass on the exact final implementation tree
(`cargo test --workspace`, including 160 root integration tests, 36 checker
tests, 33 formatter unit tests plus repository/generated verification, 36
active LSP tests with one endurance tier ignored as designed, 41 syntax tests,
and 59 active VM tests with one child fixture ignored as designed);
clippy=pass (`cargo clippy --workspace --all-targets -- -D warnings`); Rust
fmt=pass (`cargo fmt --all -- --check`). Solveig fmt checks pass for all four
canonical sources used by the course/workshops (`examples/log_audit`,
`examples/release_radar`, `examples/scry`, and `examples/ray_tracer`).
Every local Markdown link resolves; code-fence balance passes; final `git diff
--check` passes; no `.snap.new` exists. VM GC stress was not run because this
slice changes documentation and integration-test ownership only, with no VM,
heap, lowering, scheduler, or runtime behavior. Benchmarks were not run because
the documentation repeats existing controlled demonstrations but makes no new
performance claim. No commit was made.

Architecture/registry/library audit: Decision #174 records the landing-page,
documentation-map, two-application curriculum, workshop, and canonical-source
ownership policy, superseding Decision #167 only where it required
documentation-owned miniature projects. No compiler/runtime/public-library type
or representation changed, so TYPE_REGISTRY.md is unchanged. No dependency was
added, so LIBRARIES.md is unchanged. The compiler and VM remain the authorities
for language/evaluation behavior; Prelude/std source remains the public API
authority; checked applications and golden fixtures remain the complete
listing/evidence authority.

Next: Every active planned phase remains complete. Owner selection is required
before more implementation work: either reactivate deferred Phase N at N1 to
design the REPL evaluation model, or promote one specific Backlog item. The
existing recommended Backlog candidate remains profiling implicit-library
checking, whole-program merge/lowering, and cache invalidation before selecting
any compiler caching or incremental framework.

### 2026-11-10 — MINIMAL NON-DUPLICATING README DONE

Did: Applied the owner-approved compact README follow-up. The landing page now
contains only a short language description and status statement, one small
standalone `Greeting` sum/pattern example, source installation, the essential
`solveig --project-root` command, and links to the tutorial, documentation
map, Prelude, standard library, and package reference. Removed the Log Audit
walkthrough, expected report, application portfolio, CLI/editor feature
catalog, current-boundary catalog, and contributor validation commands; their
existing documentation owners remain unchanged.

Evidence: the README example passes a direct verified run
(`target/debug/solveig --verify-core --project-root .readme_example_check`,
printing `Hello, Solveig!`) and Solveig formatter check before the temporary
package was removed. A repository search confirms its `Greeting`,
`renderGreeting`, `Formal`, `Casual`, and `Good day` identifiers/text do
not occur in `docs/`, `examples/`, `tests/`, or `lib/`. Local Markdown
links resolve, Rust formatting remains clean, `git diff --check` passes, and
no `.snap.new` exists. The full workspace suite and clippy had already passed
on the surrounding documentation slice; they were not rerun because this
follow-up changes one Markdown file plus ignored planning records only. VM GC
stress and benchmarks are not applicable. No commit was made.

Architecture/registry/library audit: Decision #175 records the minimal README
scope and non-repetition rule, superseding only Decision #174's broader landing
page content. No compiler/runtime/public-library type, dependency, or
representation changed; TYPE_REGISTRY.md and LIBRARIES.md remain unchanged.

Next: Every active planned phase remains complete. Owner selection is required
before more implementation work: either reactivate deferred Phase N at N1 to
design the REPL evaluation model, or promote one specific Backlog item. The
existing recommended Backlog candidate remains profiling implicit-library
checking, whole-program merge/lowering, and cache invalidation before selecting
any compiler caching or incremental framework.

### 2026-11-10 — FAST COMPILER CONFORMANCE AND EXPLICIT TEST TIERS DONE

Did: Replaced the monolithic default test schedule with a compiler-owned fast
gate and explicit comprehensive tiers without deleting or weakening any
existing test. The root `cargo test` target now runs one conformance binary with
30 successful programs, 42 structured-diagnostic cases, a cold-versus-reused
`Compilation` equivalence regression, and a verified CLI smoke. Successful and
diagnostic cases each reuse one explicit compilation only for immutable
Prelude/standard-library package artifacts; every case replaces the complete
local source, invalidates retained local artifacts, and successful runs create
a fresh VM. Failures aggregate by case instead of stopping at the first source.

Added a dependency-free repository `xtask` and the `fast`, `host`, `ide`,
`examples`, `stress`, and `all` tiers. `cargo xtask test all` enables all test
features in one workspace invocation, so the complete gate includes every
crate unit, all 160 existing integration tests, and the full LSP suite without
compiling three feature graphs in sequence. The old integration binary is
gated only from the default root command by `comprehensive-tests`; the full LSP
adapter suite similarly uses `ide-tests`, while its small semantic-token unit
remains in the default crate tests. Host fixtures continue to use temporary
paths and loopback services. Examples remain acceptance and teaching consumers,
not the sole semantic evidence for a language rule.

Documented the contributor workflow and test-placement policy in
`docs/testing.md`, linked it from the documentation map, updated the affected
workshops, and made STARTER_PROMPT's complete validation command unambiguous.
Decision #176 records the scheduling and ownership policy; ARCHITECTURE and
PLAN_OVERVIEW record `xtask` and the fast/complete invariants. No production
dependency was added.

Evidence: the previous unchanged-tree `cargo test --workspace --no-fail-fast`
baseline was 351.53 seconds wall time, with the integration binary alone taking
105.84 seconds. The final warm fast gate (`/usr/bin/time -p cargo xtask test
fast`) passes in 20.18 seconds wall time; its 72-case compiler corpus, reuse
regression, and CLI smoke report 16.34 seconds. The final complete gate passes
(`cargo xtask test all`): conformance=4 harness tests; comprehensive
integration=160/160; LSP=36 active plus its isolated environment child and one
explicitly ignored 1,000-edit stress test; formatter verification=2; checker=36;
formatter units=33; syntax=41; VM=59 active with one child fixture ignored; all
remaining workspace units pass. `cargo build --workspace`=pass; `cargo fmt
--all -- --check`=pass; `cargo clippy --workspace --all-targets --all-features
-- -D warnings`=pass; final `git diff --check`=pass; no `.snap.new` exists. The
focused `cargo xtask test host` tier also passes after excluding the
application-scale ray tracer and other example acceptances owned by
`cargo xtask test examples`. The
first sandboxed complete run correctly failed only because loopback binds were
denied; the same hermetic suite passed with local-loopback permission. VM GC
stress was not run because this slice changes only test orchestration, test
code, feature gates, and documentation—not VM, heap, lowering, scheduler, or
runtime behavior. No benchmark suite was run; direct test-command timing was
necessary to verify the requested feedback-latency change. No commit was made.

Architecture/registry/library audit: `xtask` is repository-only and no
production crate depends on it. The conformance runner uses the existing
`Compilation`, package cache, core verification, and VM execution paths; it
adds no compiler/runtime stored type, public language API, global state,
scheduler, timer, dependency, or host effect. TYPE_REGISTRY.md and LIBRARIES.md
therefore remain unchanged.

Next: Every active planned phase remains complete. Owner selection is required
before more implementation work: either reactivate deferred Phase N at N1 to
design the REPL evaluation model, or promote one specific Backlog item. The
existing recommended Backlog candidate remains profiling implicit-library
checking, whole-program merge/lowering, and cache invalidation before selecting
any compiler caching or incremental framework.

### 2026-12-11 — HARDEN-003 GUARANTEED IO CANCELLATION AND SHUTDOWN DONE

Did: Reworked the host-IO boundary so completed, failed, interrupted, and
explicitly exited `main` outcomes all interrupt and drain structured sibling
threads without waiting indefinitely for an abandoned blocking host call. The
streaming embedding API now transfers ownership of its input and output
streams. Independent input, stdout, and stderr workers prevent a blocked
terminal read from monopolizing ordered output, while four finite general
workers own filesystem, DNS, entropy, HTTP, and handle state and can be safely
detached when a platform call has no cancellation primitive. Idle workers get
one shared bounded shutdown grace period for flushing.

Preserved stronger resource protocols instead of weakening them: strict
process work remains on a scoped worker with explicit cancellation and
unconditional direct-child termination/reaping; streaming processes keep their
manager-and-pipe cleanup; sockets and TLS retain exact readiness-registration
cancellation; streaming HTTP upload resources retain explicit shutdown and
join. Decision #180 documents the cancellation, boundedness, or safe-isolation
contract for every IO request family. ARCHITECTURE, TYPE_REGISTRY, VM/IO/error,
HTTP, standard-library, concurrency, and tutorial documentation now describe
the implemented topology and its portability boundary.

Added two hermetic regressions. The VM-level gated reader proves that a child
which has actually entered a never-returning host read cannot block main's
output or runtime return. The comprehensive language-level test proves the same
contract through real `spawn`, `readLine`, `sleep`, and `printLine` code. Both
release their artificial reader only after observing runtime completion, so
the tests cannot pass through an EOF race.

Evidence: normal VM tests pass (`cargo test -p solveig-vm`: 67 active, one
child fixture ignored); the release verifier passes (`cargo test --release -p
solveig-vm bytecode::verify::tests`: 7); VM GC stress passes
(`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`: 67 active, one ignored). The
authoritative complete gate passes on the final implementation tree (`cargo
xtask test all`): conformance=5/5, comprehensive integration=164/164 including
the blocked-input regression and HTTP/TLS/process cleanup coverage, VM=67
active, plus every workspace unit and doc target. Rust formatting passes
(`cargo fmt --all -- --check`); repository-wide Clippy passes with warnings
denied (`cargo clippy --workspace --all-targets --all-features -- -D
warnings`); `git diff --check` passes; no `.snap.new` exists. Benchmarks were
not run because no performance claim is made. No commit was made.

Architecture/registry/library audit: Decision #180 records uniquely owned host
streams, the finite eight-worker topology, request-to-worker association, and
terminal-outcome shutdown. TYPE_REGISTRY.md owns the corresponding runtime and
handle representations. No dependency was added, so LIBRARIES.md is unchanged.
The implementation reuses the existing scheduler, interruption machinery,
request table, socket event loop, process managers, HTTP agent, and error
model; it adds no duplicate timer or scheduler, unbounded per-request thread
creation, shared VM ownership, or global mutable generator.

Next: HARDEN-004 — Process lifecycle and scheduler memory reclamation. Replace
large eager process capacities with measured/lazy storage, reclaim terminal
execution state, make identity reuse safe, bound scheduler resources with
structured defects, and add spawn/finish retention regressions.

### 2026-12-15 — HARDEN-004 PROCESS LIFECYCLE AND SCHEDULER RECLAMATION DONE

Did: Replaced the VM's append-only process arena with a runtime-owned
`ProcessTable` that separates monotonic `ProcessId(u64)` identity from reusable
`ProcessSlot` storage. A stale language `ThreadId` is now a harmless miss even
after its old slot is reused. Process stacks, continuations, binding buffers,
and temporary-root buffers start with zero capacity. Once a non-main terminal
outcome has been reported or otherwise handled, the scheduler drops the
process and releases its execution vectors; terminal blackhole waiters are
swept as well. Terminal `main` remains stored until structured sibling
shutdown completes so its returned value stays rooted.

Added deterministic transactional admission at `spawn`. The default live
process ceiling is 65,536 and the default accounted scheduler-storage ceiling
is 256 MiB, configurable with positive decimal `SOLVEIG_PROCESS_LIMIT` and
`SOLVEIG_SCHEDULER_MEMORY_LIMIT`. Accounting covers process slots, stable-id
map capacity, the free-slot list, the run queue, and live execution-vector
capacities. A rejected spawn creates no observable child and raises the new
catchable Prelude defect `ProcessExhausted` or `SchedulerExhausted`; the
existing per-process stack and heap limits remain separate. The implementation
uses the existing scheduler, defect unwinder, GC roots, interruption paths,
and structured-concurrency cleanup, with no second timer, scheduler, or global
mutable state.

Added regressions proving that 10,000 completed trivial threads retain only
`main`, allocate no eager execution buffers, and stay far below the former
eager-capacity baseline; that a retired physical slot is reused without
reusing identity and a stale kill cannot affect its replacement; and that
both admission failures roll back without leaking a process or queue entry.
Language-level tests catch each new defect under forced limits, and defect
fixtures/goldens cover the expanded closed Prelude domain.

Evidence: the fingerprint-bound `vm-runtime` profile in
`plan_v3/evidence/HARDEN-004.toml` passes normal VM tests (69 active, one child
fixture ignored), the release bytecode verifier (7), VM GC stress (69 active),
the authoritative complete repository gate (5 conformance tests, 166
comprehensive integration tests, and every workspace unit, formatter, package,
and LSP target), Rust formatting, repository-wide all-target/all-feature
Clippy with warnings denied, and `git diff --check`. Changed Solveig sources
round-trip through the formatter and no `.snap.new` remains. The first strict
Clippy pass identified panic-capable custom indexing; all production and test
callers now use the same checked typed process accessors. Benchmarks were not
run because the task makes no performance claim. No commit was made.

Architecture/registry/library audit: Decision #181 owns the stable-identity,
reusable-slot, reclamation, accounting, and spawn-recovery contract.
ARCHITECTURE and TYPE_REGISTRY record `ProcessId`, `ProcessSlot`,
`ProcessTable`, lazy `Process` storage, terminal rooting, and the expanded
`DefectKind`. The VM no longer depends on `la-arena`; LIBRARIES retains it only
for the syntax and AST arenas. No dependency was added.

Next: HARDEN-005 — Total runtime resource accounting. Extend deterministic
accounting beyond scheduler-owned process storage to every remaining retained
runtime resource, define one coherent exhaustion contract, and add adversarial
recovery tests without duplicating the existing heap, stack, scheduler, timer,
or IO ownership machinery.

### 2026-12-16 — HARDEN-005 TOTAL RUNTIME RESOURCE ACCOUNTING DONE

Did: Replaced the ambiguous live-object slot ceiling with a deterministic
logical managed-heap byte budget. `SOLVEIG_MANAGED_HEAP_LIMIT_BYTES` defaults
to 256 MiB and charges every live `HeapObject` plus exactly one owner-relative
charge for closure/constructor/partial-application fields, channel queue
values, UTF-8 strings, immutable bytes, and big-integer storage. The total is
maintained incrementally and reconciled from live objects after collection;
nursery promotion transfers ownership without double charging, and channel
mutation adjusts only its logical payload.

Routed every production string, byte, and big-integer publication through the
same checked interpreter boundary. One byte value or aggregate payload larger
than the entire budget now raises catchable `HeapExhausted` before publishing a
heap object, and byte/big-integer side stores use fallible reservation where
the host API exposes it. Crossing the total budget retains the existing full-
collection recovery path before reporting exhaustion. The language-level
regression proves recovery under a 256 KiB budget rather than relying on a
host allocation failure.

Kept managed heap, scheduler storage, and host IO as explicit ownership
domains. Decision #182 records that scheduler tables and execution capacities
remain under Decision #181's admission budget, while bounded IO buffers,
handles, sockets, worker tasks, and scoped child processes remain owned by
their request/lifecycle protocols until a result is copied into managed
storage. ARCHITECTURE, TYPE_REGISTRY, VM/error/capacity docs, Prelude defect
documentation, and the ray-tracer capacity guide now describe the exact
implemented units and boundaries. No dependency, duplicate scheduler/timer,
or global mutable accounting state was added.

Evidence: the fingerprint-bound `vm-runtime` profile in
`plan_v3/evidence/HARDEN-005.toml` passes normal VM tests, the release bytecode
verifier, VM GC stress, the authoritative complete repository gate, Rust
formatting, repository-wide all-target/all-feature Clippy with warnings denied,
and `git diff --check`. Focused regressions additionally prove mixed variable-
size values are counted once, nursery promotion preserves the logical total,
oversized values and aggregate payloads are rejected before publication, and
the public defect is catchable. Changed Solveig source is formatter-canonical
and no `.snap.new` exists. Benchmarks were not run because no performance claim
is made. No commit was made.

Architecture/registry/library audit: `solveig-vm` remains the sole owner of
heap, collector, scheduler, and host-runtime accounting. `ManagedAllocationError`
is an internal transient conversion into the existing `RuntimeError`/`Defect`
unwind, not stored VM state. TYPE_REGISTRY also corrects the previously stale
`ThreadId(u32)` description to the implemented stable `u64` identity from
HARDEN-004. No dependency changed, so LIBRARIES remains unchanged.

Next: HARDEN-006 — Responsive cancellable LSP checks. Move compilation off the
protocol loop, make obsolete revisions cancellable between compiler phases,
publish diagnostics only for the latest revision, and preserve bounded retained
state under burst edits and the 1,000-edit endurance gate.

### 2026-12-16 — HARDEN-006 RESPONSIVE CANCELLABLE LSP CHECKS DONE

Did: Removed synchronous compilation and mutable compiler workspaces from the
current-thread async protocol path. `ServerState` now owns only lightweight
open-document inputs, diagnostic URI history, and completed immutable
snapshots. One separately owned `CompilerState` retains incremental
`Compilation`s and is entered only from `spawn_blocking` after acquiring a
single Tokio semaphore permit. Debouncing retains one latest waiting task;
superseding revisions abort that waiter without creating another blocking job,
while one already active compiler job remains uniquely bounded.

Added cooperative driver cancellation through `CheckStatus<T>` and
`Compilation::check_cancellable`. The frontend polls before and after project
load, parse, module ordering, resolution, instance coherence, and typechecking,
and between modules during resolution and checking. Cancellation installs no
partial `CheckResult`, snapshot, or package cache. The existing revision guard
still runs immediately before completed snapshots and diagnostics are
published, and shutdown/exit invalidate active work. An individual operation
inside one module or phase deliberately runs to its next invariant-safe
boundary rather than being asynchronously preempted.

Added deterministic regressions that block compiler entry while proving hover
is served from the last completed snapshot, issue 32 replacement revisions,
and prove only one active plus one latest waiting check is retained and only the
latest revision completes. A driver regression cancels during module traversal,
then proves the next complete check succeeds with unaffected incremental reuse.
The existing 1,000-edit retained-state test passes in 212.92 seconds.

Evidence: the fingerprint-bound `lsp-retained` profile passes the focused IDE
tier, the explicit 1,000-edit retained-state endurance gate, the authoritative
complete repository gate, Rust formatting, repository-wide all-target/all-
feature Clippy with warnings denied, and `git diff --check`. Focused validation
also passes the full LSP suite, the concurrency regression, the driver
cancellation regression, and strict Clippy for both changed crates. No
`.snap.new` file remains. VM GC stress and benchmarks were not run because no
runtime/heap behavior or performance claim changed. No commit was made.

Architecture/registry/library audit: Decision #183 owns the single off-thread
compiler lane, revision cancellation, latest-only publication, and cooperative
safe-boundary contract. ARCHITECTURE and TYPE_REGISTRY distinguish protocol
inputs, compiler-owned workspaces, owned check plans, immutable completed
snapshots, and cancellable driver results. No dependency was added; Tokio's
already-approved dependency only enables its `sync` feature, so LIBRARIES is
unchanged.

Next: HARDEN-007 — Adversarial validation and fuzzing. Add time-bounded malformed
source and bytecode targets, scheduler/channel/timer/interruption state models,
GC/IO cancellation stress, and documented advisory/sanitizer/Miri coverage.

### 2026-12-23 — HARDEN-007 ADVERSARIAL VALIDATION AND FUZZING DONE

Did: Replaced the two narrow fuzz entry points with four bounded, reusable
harnesses. The parser target explicitly decodes arbitrary bytes, checks
losslessness for structured source within the accepted nesting domain, and
generates parenthesis and list depth immediately below, at, and above the
parser limit. The malformed bytecode target varies chunk/global/constructor/
constant metadata, every instruction family, match tables, bind slots, control
flow, and patterns up to the verifier's depth boundary. A second target starts
from valid programs and deterministically reaches every public
`BytecodeErrorKind`. Neither executes unverified bytes. The source-to-VM target
generates bounded arithmetic, branches, lists, and maps, then enters execution
only through the existing checked and verified driver pipeline.

Committed machine-independent seeds now live under `fuzz/corpus`; the stable
fuzz-library tests literally replay every seed. Raw parser seeds use `.seed`
rather than `.sv`, so repository source-corpus tests cannot mistake their mode
byte for Solveig text. Fixed-seed VM tests compare 512 channel operations with a
FIFO/close reference model and 64 virtual timers with a sorted interruption
model. A gated worker request proves explicit collection preserves process
roots while cancellation completes and the request is reaped, using no sleep,
public network, or wall-clock race. `cargo xtask test adversarial` runs the
corpus and models normally and with `SOLVEIG_GC_STRESS=1`.

Added pull-request CI for the complete and adversarial gates, Rust formatting,
strict workspace and separate-fuzz-graph Clippy, stale snapshot rejection, and
RustSec advisory scanning. Weekly/manual Linux hardening gives each of the four
libFuzzer targets 60 seconds with a five-second per-input timeout and 8 KiB
limit, runs the VM models under AddressSanitizer on x86_64 Linux, and runs the
pure syntax library under Miri. Documentation makes the Linux/nightly support
boundary explicit and keeps VM host workers, sockets, TLS, and processes out of
unsupported Miri claims. The independent fuzz lockfile pins the same validated
`ureq` release as production so strict linting cannot silently select a newer
host-client graph.

Evidence: all four deterministic fuzz-library tests pass; the parser
libFuzzer campaign completed 2,909 inputs in 11 seconds and found two harness
contract mistakes that were corrected before the final clean run. The three VM
models pass normally and through the adversarial GC-stress tier. The complete
VM GC-stress suite passes (75 active tests, one intentional child fixture
ignored). The authoritative complete gate passes on the final production tree:
5 conformance tests, 167 comprehensive integration tests, 75 active VM tests,
and every workspace unit, formatter, package, LSP, and doc target. Strict
workspace and fuzz-graph Clippy pass with warnings denied; Rust and fuzz
formatting checks, `git diff --check`, and the fingerprint-bound `compiler`
profile pass; no `.snap.new` remains. Nightly-only verifier/VM mutation,
AddressSanitizer, Miri, and advisory campaigns are scheduled rather than made a
global developer-toolchain prerequisite. Benchmarks were not run because no
performance claim is made. No commit was made.

Architecture/registry/library audit: Decision #184 owns the deterministic-
versus-scheduled validation split, bytecode trust boundary, time budgets, and
tool/platform support. ARCHITECTURE and LIBRARIES record the stable tier, four
fuzz targets, and fuzz-only dependency graph. No production dependency, stored
compiler/VM type, public language API, scheduler, timer, host effect, or global
mutable state changed, so TYPE_REGISTRY.md is unchanged.

Next: HARDEN-008 — Production-readiness audit. Repeat the source,
panic/unsafe, liveness, resource, dependency, adversarial, and documentation
audits across the fully hardened tree; close each finding or record an explicit
supported boundary, then produce the residual-risk and release-readiness
report.

### 2026-12-25 — HARDEN-008 PRODUCTION-READINESS AUDIT DONE

Did: Re-audited the compiler, VM, host runtime, IDE, workflow, dependency
graphs, public documentation, and every HARDEN-001 through HARDEN-007 result.
The production Rust tree contains no executable `unsafe`, unchecked access,
transmute, or mutable static. The remaining panic boundary is the centralized
internal-compiler-error path; the LSP catches compiler panics, poisons that
workspace, and rebuilds before accepting later work. Stale planning and
benchmark descriptions of a removed unchecked heap fetch are corrected.

Closed two retained-state findings. Host `HandleId`, `SocketId`, and
`ChildProcessId` values are monotonic `u64` identities separated from
live-only `BTreeMap` storage, so closing a resource releases its paths, routes,
entries, upload controls, and child metadata without allowing stale-id aliasing.
Opening and closing requests now have explicit rollback: failed opens release
their routes, while cancellation closes newly acquired file or HTTP resources
before their result can be abandoned. A closed handle still reaches the normal
typed `IOError` path through a metadata-free deterministic worker fallback.
Churn, stale-identity, rollback, cancellation, and scoped-child regressions
make those guarantees permanent. LSP workspaces now rebuild after 32,768
interned symbols and reapply current overlays, bounding symbols retained only
by superseded edits while preserving the existing one-lane, latest-revision
compiler model.

Updated the production and independent fuzz dependency graphs to non-advisory,
non-yanked selections. The 2026-12-24 RustSec database at
`33414a2a2e25a68505e69d6961660fe410126d90` reports no advisory in the
260-package production graph or 161-package fuzz graph. Pull-request CI now
audits both lockfiles. The dedicated adversarial tier passes all four committed
fuzz-corpus tests and all three deterministic VM models normally and under GC
stress. Scheduled Linux/nightly libFuzzer, AddressSanitizer, and Miri campaigns
remain an explicit platform/toolchain boundary rather than a local stable-
toolchain prerequisite.

Evidence: the fingerprint-bound `release-hardening` profile in
`plan_v3/evidence/HARDEN-008.toml` passes the authoritative complete repository
gate, the stress gate including VM GC and LSP retained-state endurance, Rust
formatting, repository-wide all-target/all-feature Clippy with warnings denied,
and `git diff --check`. The formerly failing `handles_streaming` golden is
covered by the final complete gate. No `.snap.new` remains. Benchmarks were not
run because the audit makes no performance claim. No commit was made.

Architecture/registry/library audit: Decision #185 records the stable identity,
live-only host-resource storage, request rollback, LSP interner rebuild, panic
boundary, and residual support contract. ARCHITECTURE, TYPE_REGISTRY,
LIBRARIES, HTTP design, VM/IO/concurrency/LSP/testing docs, and the release-
readiness report match the implementation. No duplicate scheduler, timer,
global generator, mutable global state, or unnecessary dependency was added.

Next: no dependency-ready hardening task remains. Run the workflow finish step;
then owner selection is required for a new task or release decision.
