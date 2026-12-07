# Phase R — Repair: inference correctness, CST structure, IDE architecture

Hard gate before S, T, I and everything after. This phase fixes correctness
bugs and architectural drift found in the third review (`SOLVEIG_REVIEW_3.md`,
required reading before R1).

Nothing here is a new feature. Golden run output stays byte-identical except
where a task explicitly authorises a change (R1 and R3 do; the rest do not).

**Read before starting:** `SOLVEIG_REVIEW_3.md`, `ARCHITECTURE.md` in full,
`THEORY.md` §Qualified-types and §CST, `LIBRARIES.md`.

---

## Part 1 — Type inference correctness (R1–R2)

### R1 Predicate splitting and constrained generalization

**The headline bug.** A definition without a signature whose class constraints
are not fully concrete is currently *rejected* instead of generalized.
`double x = x + x` should infer `∀a. Num a => a -> a`; instead it produces
`TC0013 UnsatisfiedConstraints`.

**Where it goes wrong**, precisely:
- `constraints.rs::generalize_top_level_type_with_subst` collects existentials
  from the *type only* and wraps in `TyForAll(binders, [], body)` — an empty
  predicate list.
- `constraints.rs::unresolved_wanteds` treats every wanted that `entail` cannot
  discharge as an error.
- There is no deferred/retained partition anywhere.
- `match_instance_type` correctly refuses to match `TyCon(Int)` against
  `TyExVar(a^)`, so the wanted simply fails. (This conservatism is *good* — it
  means there is no unsound instance selection to undo, only a missing step.)

**Implement THIH's `split`** (Jones, "Typing Haskell in Haskell" §7.4–7.5;
read it before writing code, and cite it at the function):

1. After inferring a binding group and before generalizing, zonk all
   accumulated wanteds.
2. Partition them: a predicate whose free type variables are all fixed in the
   environment is **deferred** — it propagates outward to the enclosing
   context. A predicate mentioning a variable being generalized is
   **retained**. A predicate over wholly concrete types that `entail` cannot
   discharge is a genuine **error** (today's behaviour, preserved).
3. Retained predicates become the inferred `Scheme`'s `predicates`, each with a
   fresh `EvVarId`, and the elaborated body is wrapped in `EvAbs` for each — in
   the same order the scheme lists them. Today `wrap_inferred_quantifiers`
   wraps `TyAbs` only; it must wrap evidence lambdas too.
4. **Ambiguity check:** a retained predicate whose type variables do not all
   appear in the generalized type is ambiguous. Report it as a new diagnostic
   code with a message naming the predicate and suggesting an annotation.
5. **No defaulting.** Ambiguity is always an error the user resolves with an
   annotation (owner decision — predictable over convenient). Record this in
   DECISIONS.md so nobody adds Haskell-style defaulting later by reflex.

**Extend the core linter** (`core_lint.rs`) to reject a definition whose
`Scheme.predicates` and `EvAbs` binders disagree in count or order. This class
of bug reached production precisely because the linter did not check it.

**Tests — write these first; they must fail before the fix:**
- `double x = x + x` infers `∀a. Num a => a -> a`.
- A mutually recursive pair, neither annotated, both needing `Eq a`, infers the
  constraint on both.
- Superclass entailment through an inferred constraint: a body using `less`
  infers `Ord a`, and using `eq` in the same body does *not* add a redundant
  `Eq a`.
- A deferred predicate: an inner `let` whose constraint is fixed by the
  enclosing signature does not leak into the inner binding's type.
- Ambiguity: `showRead s = show (read s)`-shaped code (a class variable absent
  from the type) is reported as ambiguous, not as unsatisfied.
- A genuinely unsatisfiable concrete constraint still errors with `TC0013`.
- **A new golden `tests/golden/types/inferred/` where no definition has a
  signature**, pinning inferred schemes. The existing `checker_api` golden
  gives *every* definition an explicit signature, which is exactly why this bug
  survived — that gap is the lesson.

Golden diagnostics change for cases that previously errored and now check.
Authorised; explain each in the PROGRESS entry.

### R2 Binding-group hygiene

Smaller correctness and quality items in the same code:

- `solve_inference(Context::new(), ...)` discards `group_ctx` for
  non-placeholder definitions. Harmless today (that path only runs for a
  single non-recursive definition) but fragile; thread the group context
  uniformly.
- The group loop `break`s on the first error, losing diagnostics for sibling
  definitions in the same group. Collect and continue.
- Verify the SCC condensation ordering in `solveig-resolve`'s module graph has
  the same explicit tie-breaking as `solveig-check`'s `dependency_ordered_sccs`
  (sorted components, tie-broken by lowest index). If not, module check order
  can vary between runs — a determinism hole under invariant I13.

---

## Part 2 — CST structure (R3–R5)

The CST is lossless — every token is placed, with a build-time assert — and
that part is right. Its *structure* is not yet usable by a formatter, and two
of the problems are the root cause of the hover heuristics fixed in Part 3.

### R3 Trivia ownership and node spans

**Problem.** Leading trivia lands inside the innermost node, so node spans
include preceding whitespace:

```
NamePath @33..37
  Whitespace @33..34 text=" "
  UpperIdent @34..37 text="Int"
```

`NamePath` spans `" Int"`. Consequences: node spans are untrustworthy (which is
*why* hover needed an `is_atomic_source_span` guard), selection ranges include
whitespace, and a formatter cannot control spacing at the parent level because
the space is buried in the child it is about to emit.

**Fix.** Attach trivia to tokens as leading/trailing lists, or keep trivia as
siblings but always at the parent level between meaningful children — never
inside a leaf. Compute node spans from meaningful tokens only. Text
reconstruction (invariant I11) must still be byte-exact, and that test is the
proof the change is safe.

### R4 Deliberate comment attachment

**Problem.** Attachment is positional accident. In the `doc_comments` golden,
`-- | Top-level docs.` (documenting `main`) is a child of **Module**, before
`ImportList`; `-- | Type docs.` is a child of `DefinitionList`; `-- |
Constructor docs.` is inside `Constructor`; `-- ^ trailing docs` is a
`DefinitionList` sibling *after* the definition. Three different levels, so
doc-comment lookup must re-derive attachment by scanning spans — exactly what a
CST was supposed to eliminate.

**Fix.** Port rust-analyzer's `n_attached_trivias` approach: when a node
finishes, decide by newline-counting how many trailing trivia tokens belong to
it; attach leading comments to the node that *follows*. Then replace H7's
span-scanning doc-comment attachment with a tree query.

### R5 Structural cleanups

- **Collapse single-child wrapper chains.** `1` is currently
  `Expr → OpChain → OpOperand → AppExpr → AtomExpr → Int`; the type `a` is
  `Type → QualifiedType → TypeArrow → TypeApp → TypeAtom → NamePath → Ident` —
  seven nodes for one identifier. Do not emit a node that would have exactly
  one child node and no meaningful tokens of its own. **Keep `OpChain` flat**
  (operands and operator tokens as siblings, pre-fixity) — that is correct and
  deliberate.
- **Split `FunctionOrSignature`** into `Signature` and `FunctionDef`. The
  parser currently does not commit, so every consumer re-inspects tokens.
- **Add `ParenExpr` and `ListExpr`** (and `TupleExpr` if tuples exist). Parens
  and brackets are currently bare tokens inside `AtomExpr`; a formatter needs to
  ask "is this parenthesized?" to decide redundant parens after fixity
  resolution and how to indent contents.
- **Drop the empty `ImportList @0..0`** when a module has no imports.
- **Spans-only CST.** Remove interning from the lexer: `Token::Ident(Symbol)`
  becomes a span-carrying token, and interning moves to CST→AST lowering. This
  makes `solveig-syntax` `Session`-free, makes CST goldens independent of
  interner state, and keeps parallel parsing possible later. Update
  `semantic_tokens.rs`, which reads `cst.tokens()` directly.
- Adopt `text-size` and `la-arena` here (LIBRARIES.md) since these types are
  being rewritten anyway.

All ten CST goldens change. Expected, and they are the verification.

---

## R5b — Repair what R5 got wrong (do this before R6)

R5 met its stated acceptance criteria — `Token` is `Copy` and payload-free, the
lexer and parser take no `Session`, zero interning below lowering, literal
cooking moved to `lowering/literals.rs`, `text-size` and `la-arena` adopted.
Three things are nevertheless wrong, and one is a design defect that will break
R9.

### R5b.1 `lowering/` is a second parser — replace it with a CST walk

**Evidence.** `crates/solveig-syntax/src/lowering.rs` defines
`struct AstLowerer` holding `tokens: Vec<PosToken>`, `events: Vec<Event>`,
`cst: Option<&'a SyntaxTree>`, `cst_nodes`, plus `checkpoint`/`restore`,
`start_node`/`finish_node`, `peek_kind`, `current`, `advance`, `at`, `at_eof`,
`error`, `push_error_diagnostic`. `lowering/module.rs` defines
`parse_module_surface`, and so does `parser/module.rs`. The `lowering/` tree
mirrors `parser/` file for file (`decl.rs`, `expr.rs`, `pattern.rs`, `ty.rs`,
`name_path.rs`, `operators.rs`), 61 functions against the parser's 55. The CST
is consulted only in `lowering/docs.rs`, and then through
`self.cst?` — an `Option`.

This is a second parser. It walks the token stream and re-derives the tree
rather than reading the tree the parser already built.

**Required end state, checkable:**

1. `struct AstLowerer` is renamed `CstToAst` (or `AstBuilder`) and its methods
   are all `lower_*`. **No method named `parse_*` may exist in
   `crates/solveig-syntax/src/lowering/`.** Verify:
   `grep -rn "fn parse_" crates/solveig-syntax/src/lowering/` returns nothing.
2. The struct's fields are exactly: `session: &Session`, `file: FileId`,
   `source: &str`, `cst: &SyntaxTree`, `diagnostics: Vec<Diagnostic>`.
   **`cst` is not an `Option`.** No `tokens` field, no `events` field, no
   `cst_nodes`, no `next_node`.
3. The following must not exist anywhere under `lowering/`: `checkpoint`,
   `restore`, `advance`, `peek_kind`, `current_kind`, `at`, `at_eof`,
   `start_node`, `finish_node`, `emit_remaining_tokens`.
4. `grep -rn "fn parse_module_surface" crates/` returns exactly one hit, in
   `parser/module.rs`.

**How to implement it.** Lowering becomes a recursive descent over
`SyntaxNode`s, dispatching on `SyntaxKind`:

```rust
fn lower_module(&mut self, node: SyntaxNode) -> (Vec<ImportDecl>, SurfaceProgram)
fn lower_definition(&mut self, node: SyntaxNode) -> Option<SurfaceDef>
fn lower_expr(&mut self, node: SyntaxNode) -> Spanned<SurfaceExpr>
fn lower_pattern(&mut self, node: SyntaxNode) -> Spanned<SurfacePattern>
fn lower_ty(&mut self, node: SyntaxNode) -> Spanned<SurfaceTy>
```

Each reads its node's children, skipping trivia, matching on child kinds. There
is no cursor and no lookahead: the tree already encodes the structure the parser
decided. Where lowering currently *decides* something (which it must not), that
decision belongs in the parser as a distinct `SyntaxKind` — R5 already added
`Signature`/`FunctionDef`, `ParenExpr` and `ListExpr` for exactly this reason,
so use them.

The `CstId` on each AST node comes from the node being lowered — it is read, not
allocated. Delete the `cst_nodes`/`next_node` allocation machinery.

Malformed input: an `Error` node, or a node missing an expected child, produces
a diagnostic and (where the shape allows) a partial AST node. Never a panic, and
never a re-parse attempt.

**Reference to follow:** rust-analyzer's `hir_def` lowering of `ast::*` nodes,
which is a pure tree walk with no cursor. Cite it in the module `//!` header.

**Risk and mitigation.** This is the largest rewrite in Phase R. Do it one
syntactic category at a time — types, then patterns, then expressions, then
declarations, then module — keeping the build green between them by leaving the
old code path in place until its replacement passes. All golden suites must be
byte-identical at every commit; the AST is the same, only its construction
changes. **If a golden moves, you have changed parsing behaviour: stop and
report.**

### R5b.2 Parent node spans must contain their children

**Evidence.** `tests/golden/cst/doc_comments/expected.txt` line 1 is
`Module @21..221`, and its first two children are `LineComment @0..20` and
`Newline @20..21` — children outside the parent's span. Every other CST golden
starts at `@0`; this one starts at 21 because the file opens with a comment.

**Why it matters.** R9's position resolution descends by "is this offset inside
this node, then recurse". With a leading comment, the offset is inside a child
but outside the parent, so descent fails and any position in that region
resolves to nothing.

**Fix.** A node's span is the union of its own meaningful tokens' spans and all
its children's spans, including trivia children. R3 was right that leading
trivia must not make a *leaf* node's span wider than its text — a `NamePath`
covering `" Int"` was the bug — but the containment invariant is separate and
must also hold.

**Add an assertion to the tree builder**, not just a test: after construction,
every node's span contains every child's span, and children are in
non-decreasing span order. `ice!` on violation. Structural invariants that are
only checked by goldens rot; this one is cheap to check always.

### R5b.3 One public parse entry point

**Evidence.** `parser.rs` exposes `parse` (0 callers outside the crate),
`parse_cst` (2 callers, both in `cst/tests.rs`) and `parse_source_events`
(2 callers, both in `parser/tests.rs`), while everything real goes through
`lowering::parse_source` (12 callers).

**Fix.** `pub fn parse` becomes `pub(crate)`. `parse_cst` and
`parse_source_events` move into their test modules or become
`#[cfg(test)] pub(crate)`. `lowering::parse_source` stays the crate's public
entry point. Public API exists for consumers, not for test convenience.

### R5b.4 Comment representation: state which is authoritative

Comments now appear twice — as sibling tokens in the tree (needed for lossless
reconstruction) and as `leading-comment`/`trailing-comment` attachments on
tokens (from R4). That is defensible, but nothing says which a consumer should
read.

**Fix.** Document in `cst.rs`'s `//!` header: *the token stream is authoritative
for text reconstruction; the attachment lists are authoritative for
"which declaration does this comment document". A consumer must not derive
attachment by scanning spans.* Add one test asserting a comment appears exactly
once in reconstructed text and exactly once in an attachment list.

### R5b.5 Remove the last throwaway `Session`

`crates/solveig-driver/src/compile/code_actions.rs:308` still calls
`Session::new()`. Find what it needs and pass the real one. (Hover's throwaway
`Session` is already gone as a side effect of R5 — `hover_token_at` now calls
`lex(FileId(0), ...)` with no session. The re-lex itself is deleted in R9.)

### R5b exit criteria
- The four checkable facts in R5b.1 hold; `grep -rn "fn parse_" crates/solveig-syntax/src/lowering/` is empty.
- Tree builder asserts span containment and child ordering; `doc_comments`
  golden shows `Module @0..221`.
- One public parse entry point.
- `cst.rs` documents comment authority; the round-trip test exists.
- No `Session::new()` outside `Compilation` construction and tests.
- All golden suites byte-identical except the CST goldens' `Module` spans.

---

## Part 3 — IDE architecture (R6–R11)

### R6 `Names` becomes non-mutating during check

**Evidence.** `crates/solveig-check/src/inference/type_infer/check.rs` lines
447–684: `let mut names = env.names.clone();` then, repeatedly,
`checker_env.names = names.clone();` before checking each item and
`names = checker.names.clone();` after — at lines 463, 482, 517, 549, 598, 644,
684. `check.rs` contains 100 `.clone()` calls.

**Why it matters.** A module's checked artifacts therefore depend on accumulated
mutation order, not just on the module's source plus its dependencies' APIs. That
is invariant I14, and it is the blocker for lazy per-file IDE artifacts (R10) and
for salsa (permanently deferred, DECISIONS #64).

**What `Names` is used for during checking:** allocating display names for fresh
type variables. Nothing else in checking creates names.

**Required design.**

```rust
/// Names created while checking one module. Merged into the shared table once.
pub struct NameScratch {
    fresh_tyvars: Vec<(TyVarId, Symbol)>,   // or whatever the current shape is
}

fn check_and_elab_module(
    env: &TypeCheckEnv,        // borrowed, never cloned
    names: &Names,             // read-only
    module: &ResolvedModule<Span>,
) -> (CheckedModule, NameScratch)
```

The caller merges the scratch into the shared `Names` exactly once, after the
module completes. Inside checking, a fresh type variable's display name goes in
the scratch; lookups consult the scratch first, then the shared table.

**Also in this task: stop cloning `TypeCheckEnv`.** It holds nine collections
(`names`, `constructor_types`, `func_schemes`, `class_defs`, `instance_defs`,
`tycon_table`, `ctor_table`, `class_table`, `tycon_kinds`). Split it:

```rust
/// Immutable for the duration of a module's checking. Borrowed, never cloned.
pub struct ModuleTables<'a> {
    pub constructor_types: &'a FxHashMap<CtorId, Ty>,
    pub class_defs: &'a FxHashMap<ClassId, ClassDefinition>,
    pub instance_defs: &'a [InstanceDefinition<Span>],
    pub tycon_table: &'a TyConTable,
    pub ctor_table: &'a CtorTable,
    pub class_table: &'a ClassTable,
    pub tycon_kinds: &'a FxHashMap<TyConId, Kind>,
}

/// The only state that changes as a module is checked.
pub struct CheckDelta {
    pub func_schemes: FxHashMap<DefId, Scheme>,  // grows as groups generalize
    pub names: NameScratch,
}
```

`func_schemes` genuinely grows during checking (each binding group publishes its
schemes for later groups), so it is the delta, not a table. That split is the
whole point: it makes explicit which state is mutable and confines it to two
fields.

**Behaviour-preserving.** All goldens byte-identical. Measure and record check
time before and after — this is expected to be a large improvement and the
number belongs in the PROGRESS entry.

### R7 One shared kind unifier

**Evidence.** `fn unify` exists once each in `data_kind_infer.rs`,
`signature_infer.rs` and `inference/class_kind_infer.rs`, each with its own
`occurs`, `bind_meta`, `fresh_meta` and substitution map;
`signature_infer.rs` declares `kind_subst: FxHashMap<KindMetaId, Kind>` twice.

**Required design.** One module, `crates/solveig-check/src/kind_unify.rs`:

```rust
pub struct KindUnifier {
    table: ena::unify::InPlaceUnificationTable<KindVar>,
    // KindVar: ena::unify::UnifyKey, keyed by KindMetaId
}

impl KindUnifier {
    pub fn fresh(&mut self) -> Kind;
    pub fn unify(&mut self, lhs: &Kind, rhs: &Kind) -> Result<(), KindError>;
    pub fn resolve(&mut self, kind: &Kind) -> Kind;      // zonk
    pub fn default_to_star(&mut self, kind: &Kind) -> Kind;
}
```

`ena`'s `UnifyKey`/`UnifyValue` impls handle the occurs check and path
compression; do not hand-write either. All three call sites use this and delete
their local copies.

**Reference to follow and cite:** Haskell 2010 Report §4.6 (kind inference for
data and class declarations) for the defaulting-to-`*` rule, and THIH §11.
Kind graphs are tiny, so `ena` is adopted for *not owning an occurs check*, not
for speed — say so in the module header.

**Also in this task:** `KindError::occurs_check_failed(var: impl Into<String>)`
with call sites doing `format!("?k{}", var.0)` becomes `KindMetaId`, rendered at
the diagnostic boundary.

**Do NOT touch the type checker's ordered context.** Add this comment at
`solve_subtype_inner`:

```rust
// The context is ORDERED and that ordering is load-bearing: DK 2013 §4 permits
// solving an existential only to a type whose variables appear EARLIER in the
// context. A union-find table has no notion of scope, so replacing this with
// ena would silently admit exactly the unsoundness the ordering prevents.
// Kind inference (kind_unify.rs) is the only place plain HM unification is
// correct here.
```

### R8 Extract `solveig-ide`

**Evidence.** `crates/solveig-driver/src/compile/` contains 30 files, of which
these are editor features, not orchestration: `hover.rs`, `navigation.rs`,
`completion.rs` + `completion/`, `semantic_tokens.rs`, `inlay_hints.rs`,
`code_actions.rs`, `signature_help.rs`, `rename.rs`, `document_highlights.rs`,
`document_links.rs`, `editor_api.rs`, `source_lookup.rs`, and the eleven
`source_*.rs` protocol-agnostic type modules.

**Required end state.** A new crate `solveig-ide` depending on
`solveig-driver`, containing all of the above. `solveig-driver` retains
`compilation.rs`, `pipeline.rs` + `pipeline/`, `incremental.rs`, `builtins.rs`,
`show_entry.rs`, `evidence_dump.rs`. `solveig-lsp` depends on `solveig-ide`
instead of reaching into the driver.

**The test that this is right** (ARCHITECTURE.md §4, question 2): `solveig-driver`
must still compile and pass its tests with `solveig-ide` deleted from the
workspace. Verify this literally — comment the crate out of the workspace
members once and confirm.

**This task is a mechanical move. No logic changes.** Signature churn from
`&Compilation` to whatever the new crate needs is expected; behaviour changes are
not. Goldens byte-identical.

### R9 One position-resolution path

**Evidence.** `hover.rs:180` `hover_token_at` re-lexes the whole file per
request (`lex(FileId(0), &source_file.src)` — note the hardcoded `FileId(0)`,
which is wrong and only harmless because only kinds and spans are read) and then
linear-scans the tokens. `hover.rs:73` `hover_in_file_id` runs five candidate
sources through `consider_hover_candidate(best, priority, info)` with `priority:
u8`, resolving disagreement by score and span length.

**Why priority scoring is the wrong shape.** Where sources disagree, the winner
is whichever scored higher, not whichever is semantically correct — so each
wrong answer gets patched with a guard (`token_allows_semantic_hover`,
`token_allows_expression_fallback`, `is_atomic_source_span`,
`empty_list_token_span`). And because hover, goto-definition, references and
completion use *different* lookup strategies, they can disagree about what is
under the cursor: hover describes one thing and F12 jumps elsewhere.

**Required design.** One function in `solveig-ide`, used by every positional
feature:

```rust
/// What the compiler knows at a source position. The single entry point for
/// every positional IDE feature.
pub struct PositionTarget {
    pub token: TokenId,
    pub node: CstId,          // innermost node containing the token
    pub ast: Option<AstId>,   // nearest ancestor that lowered to an AST node
    pub kind: TargetKind,     // Definition | Reference | Binder | Literal |
                              // Keyword | Punctuation | Trivia | Module
}

pub fn target_at(
    artifacts: &CheckedProject,
    file: FileId,
    offset: TextSize,
) -> Option<PositionTarget>;
```

Implementation, exactly:
`cst.token_at_offset(offset)` → `cst.token_parent(token)` → walk parents until a
node carries an `AstId` → classify. **No re-lexing, no `Session` construction, no
linear scan over span tables, no priority scoring.**

Then `hover`, `definition`, `references`, `document_highlight`,
`signature_help`, `selection_range` and `completion` are each a `match` on
`PositionTarget.kind` plus a lookup in the retained artifacts.

**If `target_at` cannot answer what a feature needs, the fix is to record the
missing link at lowering time** — give the AST node the `CstId` it lacks — **never
to add a second lookup.** ARCHITECTURE.md §6.

Delete: `hover_token_at`, `HoverCandidate`, `consider_hover_candidate`,
`priority`, `token_allows_semantic_hover`, `token_allows_expression_fallback`,
`is_atomic_source_span`, `empty_list_token_span`.

**The hover token-sweep snapshot tests in `tests/lsp_robustness_api.rs` are the
referee.** They assert hover output for every token on specific lines of real
files. Some outputs will legitimately improve; each change must be listed and
justified individually in the PROGRESS entry. A change you cannot justify is a
regression.

### R10 `async-lsp`, snapshots, and honest failure

Four separate problems, all in `crates/solveig-lsp/`. Land them as four commits.

**R10.1 Switch to `async-lsp` and snapshot reads.**
`tower-lsp` is unmaintained (0.20, 2023) and its `LanguageServer` trait takes
`&self`, which forces `Arc<Mutex<ServerState>>` and means `check_all()` blocks
hover for its whole duration. `async-lsp` takes `&mut self` for notifications
and returns futures for requests.

Required shape: writes (`didOpen`/`didChange`/`didSave`) take the lock, update
overlays, and schedule a check. Reads (hover, completion, …) clone an
`Arc<CheckedProject>` snapshot out of the state and release the lock
immediately, then compute without it. A completed check publishes a new
snapshot. In-flight reads against an old snapshot are still valid — they answer
about slightly stale text, which is correct behaviour, not a bug.

Keep the existing debounce and revision-based cancellation; they are correct.
Take `lsp-types` from `async-lsp`'s re-export.

**R10.2 Lazy per-request artifacts.**
`pipeline/frontend.rs` `into_checked_project` computes inlay hints, local
hovers, semantic tokens, code actions and completion candidates for **every
module** on every check, including modules the incremental cache just let it
skip. Remove them from the check path; compute per request for the requested
file from the retained `CheckedModule`. Also stop passing `verify_core: true`
from the server — the core linter is a debug pass and must not run per
keystroke.

**R10.3 Bounded semantic tokens.**
`workspace.rs:32` `semantic_token_results: BTreeMap<String, Vec<SemanticToken>>`
is inserted into by `remember_semantic_tokens` and **never removed from**.
Meanwhile the delta path emits `start: 0, delete_count: <all>, data: <all>` — a
full resend. Choose one and record which: either (a) keep one previous result
**per URI** and compute a real diff, or (b) stop advertising delta support and
serve full only. Do not keep paying memory for a fake delta.

**R10.4 Honest failure.**
`catch_unwind(AssertUnwindSafe(...))` wraps `&mut self.compilation` and the same
instance keeps being used afterwards — after a panic mid-mutation its state is
unknown. And `Ok(Err(_)) | Err(_) => BTreeMap::new()` clears all diagnostics, so
a crash presents as a clean file. Required: on panic, log via `tracing`, keep
the previously published diagnostics, and mark the workspace **poisoned** so the
next request rebuilds `Compilation` from scratch. There are 19 `catch_unwind`
sites across `workspace.rs` and `workspace/editor_features.rs`; they should
collapse to one wrapper used by all request handlers.

**Also:** add `tracing` (request spans, check duration, cache hit/miss, poison
events); move `serde_json` and tokio `test-util` to `dev-dependencies`.

### R11 Test suite quality

- Migrate golden runners to `insta`, keeping fixtures. Add `pretty_assertions`
  and `tempfile` (`temp_root` uses clock-based names and leaks on panic).
- Two fuzz targets with `cargo-fuzz` + `arbitrary`: **parser** — never panics,
  always produces a CST whose reconstruction equals the input; **VM** — given a
  program built by the pipeline, never panics, only returns `RuntimeError`.
  Time-bounded in CI, not per session.
- Missing coverage: ambiguity errors (R1 added the positive cases; the negative
  ones are untested), let-polymorphism, and an LSP memory test over ~1000 edits
  asserting bounded growth (meaningful now that the interner is arena-backed and
  R10.3 bounds the token cache).
- `tests/golden/semantic_tokens/` has one case; extend to every token type plus
  a mid-edit unparseable file.

## Exit criteria

- R5b's five sub-criteria hold.
- Constrained signatures are inferred; the R1 test list passes; the core linter
  checks scheme/evidence agreement; `tests/golden/types/inferred/` exists.
- CST node spans exclude leading trivia; comment attachment is explicit; no
  single-child wrapper chains; `Signature`/`FunctionDef` split; CST is
  spans-only and `solveig-syntax` needs no `Session`; invariant I11 still holds
  byte-exactly.
- `Names` is not mutated during checking (invariant I14); `TypeCheckEnv` is
  split into borrowed tables plus a two-field delta; one kind unifier with the
  DK comment in place.
- `solveig-driver` compiles and passes tests with `solveig-ide` removed from the
  workspace.
- One `target_at`; the deleted-function list in R9 greps clean.
- `solveig-ide` exists; the driver is orchestration only; ARCHITECTURE.md §4's
  three tests pass for every module in both crates.
- One position-resolution path; no re-lex, no throwaway `Session`, no priority
  scoring; `async-lsp` with snapshot reads; artifacts computed lazily;
  `verify_core` off in the editor; semantic-token cache bounded; failures
  logged and visible rather than silently clearing diagnostics.
- `insta`, `pretty_assertions`, `tempfile`, `tracing` adopted; both fuzz
  targets run clean for a bounded time in CI.
- Golden run output byte-identical apart from R1's and R3's authorised changes.
