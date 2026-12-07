# Phase B — Core representations consistent with the theory

Still behavior-preserving at the golden-run level (diagnostic wording may
improve; update diag goldens deliberately). This phase makes the core AST and
checker state theory-shaped so Phase C (evidence) lands on solid ground.

Theory: THEORY.md §DK-bidirectional, §Qualified-types, §Arbitrary-rank.
Review doc §9. Key papers: Dunfield–Krishnaswami 2013 ("Complete and Easy"),
Peyton Jones et al. "Practical type inference for arbitrary-rank types",
Jones "Typing Haskell in Haskell".

## Tasks

### B1 Typed identity in the core AST
- `solveig-ast` gains ID types + tables:
  `TyVarId(u32)` (universals), `EvarId(u32)` (existentials — distinct type!),
  `TyConId(u32)`, `CtorId(u32)`, `ClassId(u32)`, `DefId` (from A4),
  `KindMetaId(u32)`.
  Tables (built by resolve, consumed everywhere): `TyConTable` (name, kind,
  DataDefinition or primitive marker), `CtorTable` (name, TyConId, field
  types, full type, tag), `ClassTable`.
- Core AST changes:
  - `TypeExpr` → `Ty`: `Var(TyVarId) | Evar(EvarId) | Con(TyConId) |
    App(..) | Arr(..) | ForAll(TyVarId, Kind, Box<Ty>) | Unit`.
    **`Qualified` is REMOVED from `Ty`** (see B2).
  - `Kind`: `Star | Arrow | Meta(KindMetaId)` (Var(String) dies).
  - `TermExpr::Var(String)` → `Var(VarRef)` where
    `VarRef = Local(Symbol /*binder name*/) | Global(DefId)`; `Con(CtorId)`.
    (Locals stay name-based within a body; the checker's ordered context keys
    them — converting locals to indices is Phase E/lowering territory,
    unchanged.)
  - Pretty-printing (`Pretty`) takes `&Session` and the tables; delete every
    `split('.')`. Display of universals/evars: maintain a `Vec<Symbol>` of
    user-facing names per TyVarId; evars print as `?0, ?1` (or `a^n`) from ID.
- Fresh names in the checker become `EvarId`s from a counter — delete
  `fresh_evar_name` string formatting; the ordered `Context` keys entries by
  `EvarId`/`TyVarId`. `occurs_check` takes an `EvarId` and matches ONLY
  `Evar` (fixing the current conflation of TyVar/TyExVar in occurs/substitute
  — record the old behavior in DECISIONS.md when you delete it).
- Delete `defid_to_legacy_string`. Downstream (class_elab/lowering/VM
  constructor tables) still needs names for dumps/display: they now read the
  tables. `constructor_arities: Vec<(String,u16,u16)>` →
  `CtorInfo { ctor: CtorId, tag: u16, arity: u16 }` + a name lookup via
  Session at display time; VM Bool discovery by string is fixed in B4.
- This is the biggest mechanical task in the plan. Do it in sub-commits per
  crate, keeping the build green between crates via temporary conversion
  shims that are deleted at the end of the task. Golden suites are the referee.

### B2 Stratified types with higher-rank preserved
- Because higher-rank stays (locked decision #1), `ForAll` remains a `Ty`
  former. Constraints do not: qualified types may appear ONLY as part of a
  scheme-shaped annotation. Representation:
  - `Scheme { quantifiers: Vec<(TyVarId, Kind)>, predicates: Vec<Predicate>,
    ty: Ty }` stays the sole home of predicates.
  - Surface annotations that nest constraints under foralls
    (`(forall a. Eq a => a -> Bool) -> Int`) are the higher-rank + qualified
    combination. Follow "Practical type inference for arbitrary-rank types"
    §4 for sigma/rho stratification: internally represent an annotation as
    `SigmaTy` = ∀ᾱ. π̄ ⇒ ρ where ρ's arrow codomains may again be SigmaTy.
    Concretely: add `Ty::QualForAll` NO — instead attach constraints to the
    binder group: `Ty::ForAll(binders: Vec<(TyVarId,Kind)>, ctx:
    Vec<Predicate>, body)`, i.e. n-ary forall carrying its context. A bare
    `π ⇒ τ` without binders is represented as `ForAll([], π, τ)`.
    Enforce by construction + a `wf_ty` check (no ForAll directly under App;
    contexts only via ForAll).
  - Subtyping: the current cases that silently *skip* `Qualified` are
    replaced. For Phase B (pre-evidence), when subtyping meets contexts:
    left-forall instantiation also *emits the instantiated predicates as
    wanteds* (this matches what instantiate_scheme already does for top-level
    schemes — unify the two paths); right-forall skolemization brings the
    predicates into `givens` for the duration (scoped push/pop). This is the
    DK forall rules extended per THEORY.md §Qualified-under-forall. Write it
    carefully; add checker unit tests: a rank-2 constrained argument
    (`useEq : (forall a. Eq a => a -> a -> Bool) -> Bool`) applied to `eq`
    must check; applying a function lacking the constraint must fail.
- Update `peel_*` helpers; delete `peel_qualified`.

### B3 Primitive types replace fake data
- `TyConTable` gets compiler-registered primitives at session init:
  `Int`, `Float`, `Char`, `String` (all kind `*`, no constructors), and
  `IO` (kind `* -> *`, abstract) — registered now, used in Phase D.
  `Bool` stays an ADT but becomes **compiler-defined**: the driver injects its
  DataDefinition with fixed CtorIds/tags (True=tag Bool.0, False=Bool.1)
  before the prelude is resolved; delete `data Bool`, `data Int = MkInt` from
  `prelude/builtins.sv` (keep re-exports so user code still sees the names via
  the prelude module API). `Unit` stays a Ty former (fine).
- Checker's `int_type()`/`bool_type()` return `Ty::Con(session.tycon.int)`
  etc. from a `PrimTys` struct on the Session — no name lookups.
- Exhaustiveness: `is_open_primitive_type` keys off primitive TyConIds
  (Int/Float/Char/String open; Unit/Bool/user ADTs closed via B5).
- Golden suites must stay green (Bool tags may shift constructor tag order —
  if runtime display output changes ordering anywhere, that's a red flag;
  investigate rather than re-golden blindly).

### B4 VM identity cleanup
- `BoolCache` is filled from the known Bool CtorIds/tags passed through
  lowering metadata — delete `find_bool_tag(...,"True")` string search.
- `display.rs`: delete the name-sniffing `try_nat/try_list/try_pair`
  heuristics? NO — keep output stable for now (golden!), but key the sniffing
  on CtorIds for the known prelude List/Pair (looked up via the ctor table
  passed to display) instead of string `base_name` comparison. The heuristics
  die properly in Phase D when `Show` lands (task D8).
- `Trap` stops panicking: VM `exec` returns
  `Result<Value, RuntimeError { message, .. }>`; driver renders it as a
  runtime error diagnostic-ish message (no span; fine). Add a golden diag/run
  case for a deliberate trap (inexhaustive-at-runtime is impossible now that
  coverage is checked, so use a division by zero once D introduces it; for
  now, test via a hand-built program in a VM unit test).

### B5 Exhaustiveness consumes DataEnv; redundancy warnings
- `check_case` signature: takes `&TyConTable`/`&CtorTable` (a `DataEnv` view)
  instead of `HashMap<String, TypeExpr>`. Delete
  `ConstructorEnv::from_constructor_types`, `constructor_shape`,
  `match_type_template`, `strip_type_prefixes` — field types of a constructor
  at a scrutinee type are computed by instantiating the ctor's declared field
  types with the scrutinee's type arguments (the tables hold `ty_params` and
  declared fields; write `instantiate_ctor_fields(ctor, ty_args) -> Vec<Ty>`
  with a unit test on `Cons : a -> List a -> List a` at `List Int`).
- Add redundancy: after exhaustiveness, for each arm i, test usefulness of
  arm i's row against rows 0..i; if not useful → Warning "unreachable
  pattern" (new code TC0017, Severity::Warning) via the sink. Non-exhaustive
  stays an Error but is *reported via the sink and checking continues* to the
  next definition (it already returns per-def; ensure one bad def doesn't
  abort the module).
- Tests: extend 0.6 tables with redundancy cases (duplicate arm; arm after
  wildcard; overlapping-but-not-redundant).

### B6 Generic annotation mapping; keep typed trees
- Write one generic `map_anno` / visitor for `TermExprNode<A,P>` (or give the
  elaborated core its own concrete node type `CoreExpr` with
  `{ span, ty, kind }` — choose, record in DECISIONS.md; concrete type is
  recommended). Delete `erase_tc_expr_to_span_expr` +
  `erase_checked_instance_defs_to_resolved` boilerplate by deriving the
  lowering view without destroying the typed tree; `Compilation` retains
  `checked: HashMap<ModuleId, CheckedModule>` after the run (I5).
- Driver API: `Compilation::hover(file, offset) -> Option<String>` returning
  the pretty type of the innermost node containing the offset (walk the typed
  tree). One integration test. This is the LSP-readiness proof, delivered
  early and cheaply.

## Exit criteria
- `grep -rn "split('.')\|format!(\"{}.{}\""` in compiler crates → zero
  semantic hits.
- No `String`-typed type variables/evars anywhere in `solveig-check`.
- Golden run suite byte-identical; diag suite updated only where wording
  intentionally improved; new HRT-constraint checker tests green.
- `hover` test green.
