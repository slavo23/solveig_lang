# Solveig — Third Review (post Phase M and H)

Review of the repository after Phase M (runtime safety) and Phase H (CST
foundation plus the language server, H1–H21). Required reading before Phase R.

172 commits. ~42k lines across 10 crates. 157 tests: 39 golden run cases, 31
diagnostic, 10 CST, 2 checker-type, 2 warning, 1 semantic-token, plus 17
integration test files.

## What is genuinely good

- **The CST is lossless and it is proven.** Every token is placed in the tree
  with a build-time assert that none is dropped. Comments, whitespace and
  newlines carry text, span and line/col. Synthetic layout tokens are marked
  and zero-width, so reconstruction skips them while structure keeps them.
- **`OpChain` is correctly flat** — operands and operator tokens as siblings,
  pre-fixity. That is the right shape for a language with user-declared fixity.
- **Incremental invalidation is correct**: source-hash comparison plus
  transitive dependent invalidation through a reverse-import map.
- **Binding-group analysis is right in structure**: SCC via a shared
  `dependency_ordered_sccs` with deterministic ordering, and monomorphic
  recursion via placeholder evars for unsignatured members while signatured
  members keep their scheme (polymorphic recursion) — matching Haskell.
- **Instance matching is conservative.** `match_instance_type` refuses to match
  `TyCon(Int)` against an unsolved `TyExVar`, so there is no unsound instance
  selection anywhere — a much better failure mode than the alternative.
- **The hover snapshot tests are strong**: token-by-token expected output over
  real example files, plus anomaly-collecting audits. That is the right test
  shape.
- **Debounce with revision-based cancellation is correct** in structure.
- **`Literal` deliberately omits `Eq`/`Hash`** because of the `f64`, and float
  patterns compare via `to_bits`. Somebody thought about that.

## Finding 1 — Constrained inference is not implemented (correctness)

`generalize_top_level_type_with_subst` collects existentials from the type only
and wraps in `TyForAll(binders, [], body)` — empty predicates. `unresolved_
wanteds` treats anything `entail` cannot discharge as an error. There is no
deferred/retained partition. So a definition without a signature whose
constraints are not fully concrete is **rejected**: `double x = x + x` produces
`TC0013` instead of inferring `∀a. Num a => a -> a`.

The test added as "recursive typeclass cases" uses `x == 0`, where the `Int`
literal makes the constraint concrete and dischargeable — the easy case. And
`tests/golden/types/checker_api/src/main.sv` gives **every** definition an
explicit signature, so the golden suite pins checking and never pins inference.
That gap is why this survived.

Owned by task R1. Needs THIH's `split`, evidence lambdas on inferred schemes, an
ambiguity check, and a core-linter rule that scheme predicates and `EvAbs`
binders agree.

## Finding 2 — CST structure is not formatter-ready

Losslessness is right; structure is not.

- **Leading trivia lands inside the innermost node**, so node spans include
  preceding whitespace (`NamePath @33..37` spans `" Int"`). This is *why* hover
  needed an `is_atomic_source_span` guard, and it makes parent-level spacing
  control impossible for a formatter.
- **Comment attachment is positional accident**: in the `doc_comments` golden,
  four doc comments land at three different nesting levels, so attachment must
  be re-derived by span scanning.
- **Single-child wrapper chains**: `1` is six nodes deep, a type variable is
  seven.
- **`FunctionOrSignature` conflates two constructs**, so consumers re-inspect
  tokens.
- No `ParenExpr`/`ListExpr`; an empty `ImportList @0..0`.

Owned by R3–R5.

## Finding 3 — Position resolution does not use the CST

`hover_token_at` constructs a **new `Session`**, re-lexes the whole file, and
linear-scans tokens — per hover request — while the CST already holds the tokens
and offers `token_at_offset`, `token_parent`, `node_at_offset`. Then
`hover_in_file_id` scores five heuristic sources in priority competition, with
four guard predicates. That is the source of the long tail of "fix hover quirk"
commits: each is a patch for position ambiguity the CST would resolve outright.

Owned by R9, after R3/R4 make spans trustworthy.

## Finding 4 — `solveig-driver` became a dumping ground

~10k lines: orchestration plus ~5k lines of IDE feature logic (`inlay_hints.rs`
1235, `semantic_tokens.rs` 660, `hover.rs` 608, completion, code actions,
signature help, navigation, rename) plus the builtin table plus debug dumps,
plus 23 `Source*` types.

The *layering* was right — those types are genuinely protocol-agnostic. The
crate was wrong. Every one of those files was added there because `Compilation`
lived there, which is the failure mode ARCHITECTURE.md now exists to prevent.
Owned by R8.

## Finding 5 — LSP robustness gaps

- **Unbounded memory growth**: `remember_semantic_tokens` inserts every result
  and never removes any. And the "delta" always emits delete-everything plus all
  tokens — a full resend. The memory cost buys nothing. Directly violates H23's
  own criterion.
- **Unsound panic recovery**: `catch_unwind(AssertUnwindSafe(...))` wraps
  `&mut Compilation` and the same instance keeps being used; and
  `Err(_) => BTreeMap::new()` **clears all diagnostics**, so a crash presents as
  a clean file.
- **Eager whole-project artifacts**: `into_checked_project` recomputes inlay
  hints, hovers, tokens, code actions and completion candidates for every module
  on every check, including ones the cache just let it skip.
- **`verify_core: true` in the editor** — the core linter runs per keystroke.
- **The check holds the async mutex**, so hover blocks during a check. Forced by
  tower-lsp's `&self` model, not a local mistake.
- **No logging at all**, which is why diagnosing editor misbehaviour was slow.
- `serde_json` and tokio `test-util` are normal dependencies but test-only.

Owned by R9–R10.

## Finding 6 — Duplicated algorithms

Kind unification is hand-written three times (`data_kind_infer`,
`signature_infer`, `class_kind_infer`), each with its own `unify`, `occurs`,
`bind_meta`, `fresh_meta` and substitution; `signature_infer` declares
`kind_subst` twice. Kind errors carry stringly payloads
(`format!("?k{}", var.0)`). Owned by R7.

Hand-rolled bitflags (`SourceSemanticTokenModifiers(u8)` with manual
`empty`/`one`/`with`/`contains`) where `bitflags` exists. Owned by R10 or
opportunistically.

## Finding 7 — `Names` mutation blocks per-file work

`check_and_elab_module` threads a **mutable** `Names`, reassigning after every
class default body, instance method and binding group. So a module's checked
artifacts are not a pure function of its source plus dependency APIs. That is
the real obstacle to computing hover or hints for one file without re-running
the project — and the reason salsa is not currently adoptable. Owned by R6.

Related: `TypeCheckEnv` (nine collections including `Names` and all three
tables) is deep-cloned per definition; ~95 `.clone()` calls in `check.rs`. Now
on the keystroke path.

## Finding 8 — The prelude's fake path

`mk_virtual_prelude_file` registers prelude modules as
`<compiler-prelude>/prelude.list.sv`. Not absolute, so `Url::from_file_path`
fails and `uri_for_file` returns `None` **silently**. Goto-definition into a
prelude symbol cannot open anything; diagnostics in prelude files cannot be
published. Combined with name-based `is_compiler_prelude_module` checks in six
places, the prelude lives on a parallel code path. Owned by Phase S.

## Test-suite assessment

Strong: the hover token-sweep snapshots, the anomaly audits, the CST goldens,
31 diagnostic goldens.

Gaps: inference is pinned nowhere (Finding 1); `semantic_tokens` has one golden
case for a large feature; nothing tests ambiguity, let-polymorphism, or LSP
memory growth; no fuzzing, so invariant I2 is verified by grep rather than by
execution. Redundancy is low — no meaningfully duplicated tests found.
