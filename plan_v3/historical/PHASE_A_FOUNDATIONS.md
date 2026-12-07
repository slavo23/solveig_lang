# Phase A — Foundations: Session, interning, spans, unified diagnostics, crate layout

Behavior-preserving. The golden suites from Phase 0 define correctness; their
output must not change except where a task explicitly upgrades a panic or an
ad-hoc string error into a proper diagnostic (those diffs are expected and the
diag `.expected` files are updated in the same task).

Theory/context: THEORY.md §Interning, §Diagnostics. Review doc §§1, 2, 4, 5.

## Tasks

### A1 Session, Symbol, SourceMap in `solveig-base`
- New types in `base` (renamed to `solveig-base` in A6):
  - `Symbol(u32)`: Copy/Eq/Hash/Ord. Interner = arena of strings +
    `FxHashMap<&'static str, Symbol>` (or the `lasso` crate — pick one and
    record in DECISIONS.md; hand-rolled is fine and dependency-free).
    API: `Session::intern(&self, &str) -> Symbol`, `Session::str(&self, Symbol)
    -> &str`. Interior mutability (RefCell or Mutex) so passes take `&Session`.
  - `FileId(u32)`, `SourceFile { path, src, line_starts: Vec<u32> }`,
    `SourceMap { files }` with `add_file`, `lookup(FileId) -> &SourceFile`,
    `line_col(FileId, offset) -> (u32, u32)` (0-based internally).
  - `Span { start: u32, end: u32 }` and `FileSpan { file: FileId, span: Span }`
    (Copy!). Delete `Span = Range<usize>` and the String-keyed FileSpan.
  - `Session { interner, source_map, diagnostics: DiagnosticSink, ... }`.
- Do NOT thread it everywhere yet; this task only builds the types + unit
  tests (intern round-trip, line_col on multiline sources incl. last line/EOF).

### A2 DiagnosticSink and Diagnostic (structured, backend-neutral)
- In `solveig-base`: `Severity { Error, Warning, Note }`,
  `Diagnostic { code: &'static str, severity, message, labels: Vec<Label>,
  notes: Vec<String> }`, `Label { span: FileSpan, message, primary: bool }`,
  `DiagnosticSink { push, has_errors, drain, sorted_by_file_and_span }`.
- Restructure `TypeError::to_diagnostic`: eliminate the triple-duplicated
  match (to_diagnostic / primary_labels_for_context / notes_for_context) by
  having each variant produce a single `DiagnosticParts { code, message,
  labels, notes }` and composing `InstanceMethodTypeMismatch` generically from
  the cause's parts. Behavior (rendered text) must stay identical — golden
  diag suite is the referee.
- New crate `solveig-report`: takes `&[Diagnostic]` + `&SourceMap`, renders via
  ariadne (color for TTY, no-color function for tests). Move
  `emit_diagnostic` here. `solveig-base` loses its ariadne dependency.

### A3 Thread Session + FileId through lexer/parser
- Lexer interns identifiers/operators: token payloads become `Symbol`.
  Parser produces a surface AST where all names are `Symbol` (NameRef becomes
  `Vec<Symbol>`), spans are the new `Span` (FileId is implicit per module —
  store `FileId` on `ParsedModule`).
- Parser error handling: replace `Result<_, ParseError>`-first-error with
  accumulation into the sink + **recovery**: on error, record diagnostic,
  skip tokens to a synchronization point (`;`, or a top-level keyword `data`/
  `sig`/`class`/`instance`/`import` at line start), and continue parsing the
  rest of the module, producing the definitions that did parse. Introduce an
  `ErrorDef` placeholder only if needed; preferable is "drop the broken def,
  keep the rest".
- Parse-error diagnostics get real spans (the offending token's span, not
  `offset..offset+1`) and code `PAR0001`+.
- Update golden diag expectations (multi-error files now report multiple
  errors). Add one new diag case: two parse errors in one file, both reported.

### A4 Resolver: ResolveError + Symbol-based names + no panics
- Replace every user-triggerable `panic!` in `src/resolver.rs` and
  `src/project.rs` with `ResolveError` variants carrying spans:
  AmbiguousImport { name, candidates }, UnknownModule, UnknownName{kind},
  DuplicateDefinition, ClassArity (from decision #2: classes/instances must
  have exactly one parameter — enforce here with a diagnostic, code RES00xx),
  CyclicImports (already stringly; make it a diagnostic listing the cycle).
- Introduce structured identity: `ModuleId(u32)` (index into a module table in
  the driver), `DefId { module: ModuleId, name: Symbol }`. `SymbolId` in
  project.rs becomes this DefId. **Resolution output stops producing dotted
  strings**: `TermExpr::Var(String)` → carries a resolved reference
  (see B1 for the core AST change; in this task, keep the core AST as-is but
  have the resolver produce the dotted string *from* a DefId in exactly one
  function `defid_to_legacy_string(session, defid)` so B1 can delete it — the
  point is that resolution logic itself now works over DefId).
- Record a per-module side table `resolutions: Vec<(FileSpan, DefId)>` for
  future goto-def (populate for term/type/ctor/class references; cheap now,
  hard later).
- Un-ignore the `#[ignore]`d ambiguous-import diag case from Phase 0.

### A5 KindError gets spans; all phases push to the sink
- `KindError` variants gain `FileSpan` (the signature/data-def span at
  minimum; the offending sub-type's span where the surface AST provides it —
  it does, resolver must stop discarding surface spans when building
  `TypeExpr`; if full fidelity is too invasive here, span-of-whole-signature
  is acceptable and noted in DECISIONS.md).
- `KindError`, `ResolveError`, `ParseError`, `TypeError` all implement
  `IntoDiagnostic`. Driver flow becomes: run phase → push diagnostics →
  if sink has errors at a phase gate, stop after finishing that phase for all
  modules (i.e., typecheck *all* modules even if one failed resolution?
  No — simpler gate: finish current phase across all modules, then stop.
  Multiple modules' errors in one run is the win).
- Add golden diag cases: kind error in a signature; errors in two different
  modules reported in one run.

### A6 Crate moves and renames
- Perform the layout from PLAN_OVERVIEW.md: rename crates, move
  `resolver.rs`/module-graph/API code into `solveig-resolve`, split
  `src/project.rs` (filesystem+orchestration → `solveig-driver`,
  graph+APIs → `solveig-resolve`), root binary becomes thin `solveig`.
  `run_project_capture` and retained state live on
  `solveig_driver::Compilation`.
- Pure mechanical move: `git mv`, fix imports, no logic edits. Do it as its
  own task/commit so the diff is reviewable.

### A7 File splits (mechanical)
- Split `solveig-check`'s `type_infer.rs` into `check.rs`, `infer.rs`,
  `subtype.rs` (subtyping + instantiate_left/right), `constraints.rs`
  (Wanted/givens/solving), `pattern_check.rs`, `env.rs` (TypeChecker state,
  TypeCheckEnv), `elaborate.rs` (elab_node/zonk). Split `class_elab.rs` into
  `names.rs` (mangling — dies in Phase C), `dict_synth.rs`, `rewrite.rs`,
  `mod.rs`. Split `resolver` per reference-kind. No logic changes; `pub(crate)`
  visibility adjustments only.

## Exit criteria
- Zero user-triggerable panics remain in resolve/check/driver (grep audit:
  every remaining `panic!` message starts with "ICE:").
- All identity in lexer→resolver is Symbol/DefId; the only dotted-string
  production site is `defid_to_legacy_string`.
- Golden run suite byte-identical; golden diag suite updated & richer
  (multi-error, recovered-parse, kind-span, ambiguous-import cases live).
- Crate layout matches PLAN_OVERVIEW.md.
