# Phase C — Evidence-producing constraint solver; delete the second search

The single most important semantic restructuring. Today the checker solves
class constraints and discards the derivations; `class_elab` then re-derives
everything by structural matching over the whole merged program, linking by
mangled strings. After this phase: the solver returns evidence terms, the
checker inserts them into the elaborated core, and dictionary desugaring is a
small mechanical pass in lowering. `class_elab`'s rewrite machinery is deleted.

Theory (read before starting): THEORY.md §Typeclasses+evidence.
Primary references: Wadler–Blott 1989; Jones "Typing Haskell in Haskell"
(entail/byInst structure); the typechecker-zoo `type-classes` crate
(https://github.com/sdiehl/typechecker-zoo/tree/main/type-classes) as the
reference implementation shape for dictionary elaboration — study its
elaboration chapter and code before writing C2/C3. Solveig differs from the
zoo in being bidirectional/higher-rank, but the evidence architecture
(dictionaries constructed at solve time, dict params for scheme contexts,
superclass fields inside dictionaries) transfers directly.

## Target semantics (write this down in code comments)

- A scheme `∀ᾱ. π̄ ⇒ τ` elaborates to a core value
  `Λᾱ. λ(d₁:π₁)…λ(dₙ:πₙ). body`, i.e. evidence lambdas after type lambdas.
- Instantiating that scheme at a call site applies types then evidence:
  `f @σ̄ ⟨e₁⟩ … ⟨eₙ⟩`, where each `eᵢ` is produced by the solver.
- Evidence grammar (new, in solveig-ast core):
  `Ev = EvVar(EvVarId)                 -- a given in scope`
  `   | EvInst(InstanceId, Vec<Ty>, Vec<Ev>)  -- instance applied to types +`
  `                                     -- evidence for its context`
  `   | EvSuper(Box<Ev>, ClassId, usize)      -- superclass field projection`
- Core term formers added: `EvAbs(EvVarId, Predicate, body)`,
  `EvApp(fun, Ev)`. (Alternatively encode as ordinary Abs/App over a Dict
  type — do NOT; keep them distinct until lowering so the core linter can
  check them.)
- Dictionaries at runtime: per class, a record with one field per method plus
  one field per superclass (superclass dicts as fields — this makes
  `EvSuper` a plain field projection and deletes today's special-cased
  `resolve_superclass_evidence_from_given`). Layout is decided by ClassTable
  order, fixed and documented.

## Tasks

### C1 Instance table + solver returns evidence
- `InstanceId(u32)` + `InstanceTable { head: Predicate (single-param!),
  context: Vec<Predicate>, class: ClassId, def_module: ModuleId, methods }`
  built during resolve/check-env construction (replacing
  `Vec<InstanceDefinition>` scans).
- Rewrite wanted-solving as THIH-style entailment:
  `entail(givens, instances, wanted) -> Result<Ev, Unsolved>`:
  1. exact given match → `EvVar`;
  2. given whose superclass closure reaches the wanted → chain of `EvSuper`;
  3. instance head match (one-way matching, head against wanted; single
     param) → recursively entail the instance context under the matching
     substitution → `EvInst(inst, tys, sub_evidence)`.
  Overlap detection moves here: when building InstanceTable, two instances
  whose heads unify → TC0014 (now per-import-scope; with whole-program
  visibility semantics kept as today — instances are global; note orphan
  instances as a Warning, new code, optional task C6).
- `Wanted` gains an `EvVarId` destination (the checker mints one per wanted
  at instantiation sites). Solving fills a `HashMap<EvVarId, Ev>` on the
  checker. Unsolved → TC0013 exactly as today (same rendering; goldens).
- Unit tests, table-driven over a tiny class hierarchy (Eq, Eq⇒Ord, instances
  for Int, Maybe a, List a, Pair a b): wanted `Eq (List (Maybe Int))` yields
  the expected nested `EvInst` tree (assert structurally); `Ord a` given ⇒
  `Eq a` wanted yields `EvSuper`; missing instance → Unsolved.

### C2 Checker inserts evidence into the elaborated core
- Instantiation (`instantiate_scheme` and the B2 forall-with-context
  subtyping path): for each predicate, mint `EvVarId` wanted, wrap the
  elaborated reference in `EvApp(..., Ev::Placeholder(evvar))`.
- Generalization/definition checking: when checking a def against
  `Scheme { quantifiers, predicates, .. }`, bind `EvVarId`s for the
  predicates as **givens** (replacing the current bare `givens:
  Vec<Predicate>` with `Vec<(EvVarId, Predicate)>`), and wrap the elaborated
  body in `EvAbs` per predicate (after the `TyAbs` wrapping that already
  happens). Same for instance method bodies with the instance context, and
  for the B2 higher-rank skolemization path (rank-2 givens get EvVarIds too —
  this is what makes constrained higher-rank arguments work uniformly).
- After solving, **zonking resolves placeholders**: `zonk_expr` replaces
  `Ev::Placeholder(v)` with the solved `Ev` (ICE if unsolved survives — but
  it can't, because unsolved already errored).
- Delete the duplicated predicate-matching logic inside `type_infer`
  (`class_elab`-style matching) — C1's entail is the single solver.

### C3 Dictionary desugaring in lowering; delete class_elab rewrite
- New pass in `solveig-lower` (`dicts.rs`), running on the typed core
  per-program (post module concatenation, which now happens HERE, at
  lowering, not before checking — move `merge_checked_modules` accordingly
  and slim it to concatenation + tag assignment):
  - Per class: synthesize a dictionary constructor (arity = methods +
    superclasses) directly at the IR level (a `CtorId` in a compiler-owned
    namespace — they no longer pollute user-visible tables/pretty output).
  - Per instance: a global whose body builds the dict, with lambdas for the
    instance-context evidence params; method bodies come from the checked
    instance methods (already elaborated with their own EvAbs).
  - `EvAbs` → lambda; `EvApp` → application; `Ev` terms compile:
    `EvVar` → the corresponding lambda-bound variable, `EvInst` → global
    instance dict applied to compiled sub-evidence, `EvSuper` → field
    projection (a `case` on the dict or a dedicated `Proj` IR node — add
    `Proj { tuple, index }` to IR+CC+bytecode? Prefer reusing single-arm
    `Case`; decide, record in DECISIONS.md).
  - Method *calls*: the checker elaborated `eq @Int ⟨ev⟩` where `eq` is the
    class method DefId — desugar to projection: `(compile ev).field[eq]`.
    Selector globals (`eq$sel`) are therefore unnecessary; delete them.
- DELETE: `class_elab/rewrite.rs`, `names.rs` mangling, dict data-def
  synthesis via fake `DataDefinition`s, selector synthesis,
  `resolve_superclass_evidence_from_given`, `match_type_pattern` — the whole
  second search. (`dict_synth` concepts move into C3's pass.)
- Golden run suite (esp. tc_* cases) is the referee: identical output.
  Expect this to shake out bugs; debug against the C1 unit tests and by
  dumping evidence trees (`--dump-evidence` debug flag: prints per-def
  solved evidence; add it, keep it).

### C4 Core linter + --verify-core (invariant I7)
- `solveig-check/src/core_lint.rs`: walks the typed core post-zonk and
  checks: no `Evar` remains in any node type; no `Ev::Placeholder` remains;
  every `EvApp`'s evidence predicate matches the function's expected context
  head; `EvSuper` indices in range; every `Var(Global(d))`/`Con(c)` exists in
  tables; spans nonempty on user-originated nodes. Violation = ICE-style
  diagnostic with the def name.
- Run under `--verify-core` and ALWAYS in tests (a test-support flag).
  From now on it's part of every suite run (I7).

### C5 Deleting the merge-before-check remnants
- Verify checking is now strictly per-module against imported
  `TypedModuleApi`s (it already mostly is) and that nothing before lowering
  sees the whole program. `TypedModuleApi.instance_defs` carries checked
  instances (with evidence) forward. Remove any now-dead whole-program
  plumbing in the driver.

### C6 [optional, parallel-ok] Orphan instance warning; `default` methods
- Orphan warning: instance defined in a module that owns neither the class
  nor the type head. Severity Warning.
- Class `default` method bodies (zoo has them): parse `where` bodies in
  class decls, check them against the method scheme with the class predicate
  as given, use them when an instance omits the method. Only do this if C1–C5
  are fully green; otherwise move to backlog.

## Exit criteria
- `class_elab` rewrite machinery deleted; `--dump-evidence` works;
  core linter green in all suites; golden run suite byte-identical.
- Diag goldens: TC0013/14/15 render as before (or better; deliberate updates
  only). New unit suites: entailment tables, higher-rank-with-context.
