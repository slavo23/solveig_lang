# Phase G — Foundation repair

Hard gate: H, I, J, K, L do not start until this phase's exit criteria hold.

Everything here is **behavior-preserving**. Golden run output must stay
byte-identical; golden diagnostics change only where a task explicitly says so.
Required reading first: `SOLVEIG_REVIEW_2.md` §§2, 3, and `CODE_GUIDE.md` in
full.

Rationale in one sentence: the compiler grew a second, global identity system
because `Session` was never threaded into `solveig-check`/`-lower`/`-vm`, and
that global system now blocks the LSP, makes `TyVarId` a packed name rather
than an identity, and cannot survive a concurrent runtime.

---

## G1 Names table: replace the global registries

**Context**: `crates/solveig-ast/src/ast.rs` lines ~140–760 (`legacy_*`
registries, `OnceLock<Mutex<…>>`, `register_*_display_name`,
`*_display_name`), and every call site (`grep -rn "legacy_\|_display_name"`).

The problem is not the *tables*, it is that they are process-global. Fix by
making them explicit state that is threaded like everything else.

- Introduce `Names` in `solveig-base` (or `solveig-ast` if it needs AST types):
  a plain struct owning the maps that the global registries own today —
  `Symbol -> &str` display names, `DefId -> name`, `TyConId/CtorId/ClassId ->
  name`, string literal pool. It is created once per compilation and **passed
  by reference** to anything that needs to print or look up a name.
- Preferred shape: put `Names` on `Session` and thread `&Session` into
  `solveig-check`, `solveig-lower` and the pretty-printers. If threading
  `&Session` into a specific deep call chain proves genuinely invasive, the
  fallback is a `&Names` parameter on the pretty/diagnostic entry points only —
  **but** the global `static` must be gone either way. Record which shape you
  chose in DECISIONS.md with the reason.
- Delete: `legacy_tycon_registry`, `legacy_ctor_registry`,
  `legacy_class_registry`, `legacy_term_name_registry`,
  `string_literal_registry`, all `LEGACY_*_TAG` constants, `legacy_tycon_id`,
  `legacy_ctor_id`, `legacy_class_id`, `legacy_symbol_id`, `legacy_def_id`,
  `VarRef::legacy_local`, `VarRef::legacy_global`, `Predicate::legacy`.
- Test fixtures that used `legacy_*` to mint IDs from names get a
  `#[cfg(test)] mod support` helper that builds a real `Session`/`Names` and
  interns properly. This is most of the mechanical work; do it crate by crate
  in separate commits.
- Acceptance: `grep -rn "OnceLock\|static .*Mutex" crates/` returns nothing in
  compiler crates; `grep -rn "legacy_"` returns nothing; all suites green and
  byte-identical.

## G2 `TyVarId` becomes a real identity

**Context**: `ast.rs` `legacy_tyvar_id` / `tyvar_display_name` /
`legacy_tyvar_name`; `check/inference/type_infer/env.rs` lines ~150–200;
`class_kind_infer.rs` ~300–330; `exhaustiveness.rs` ~652; `core_lint.rs` ~747.

Today `TyVarId` **encodes the variable's name**: up to 4 characters packed
base-40 into the integer, and names of 5+ characters FNV-hashed into 24 bits.
Consequences: same-named binders in different scopes alias; long names can
collide; names longer than 4 characters cannot be displayed and render as
`t2952790016`.

- `TyVarId` becomes an opaque counter value allocated from the compilation
  state. Every binding site (source `forall`, class parameter, data
  declaration parameter, instance quantifier, freshly generalized variable)
  allocates a **fresh** id.
- A side table `TyVarId -> Symbol` (user-facing name, if any) lives next to
  `Names` and drives display. Fresh internal variables with no source name
  display as `t0`, `t1`, … as today.
- Scoping: resolution/kind-inference maintains a scope stack mapping source
  name -> current `TyVarId`, so nested and shadowed binders get distinct ids.
- Delete the de-duplication hack in
  `env.rs::class_method_scheme_for_term_lookup` (it exists only to paper over
  aliasing) and verify the golden suites still pass without it. If they do
  not, that is a real bug the hack was hiding — stop and report it.
- **Tests (write first, they must fail before the fix):**
  1. `forall a. (forall a. a -> a) -> a -> a` — the inner and outer `a` must be
     distinct; instantiating the outer at `Int` must not affect the inner.
     Assert via `checked_project_schemes` and via a program that would
     mis-typecheck under aliasing.
  2. A definition using a type variable named `element` (7 chars) — its
     pretty-printed scheme and hover must show `element`, not `t…`.
  3. A class `class C a where m : forall a. a -> a` (method quantifier shadows
     the class parameter) checks correctly.
  4. Two long type variable names chosen to collide under the current FNV
     encoding, if you can find such a pair cheaply; otherwise note in
     DECISIONS.md that collision is unreachable-by-construction after the fix.
- Acceptance: the three tests pass, goldens unchanged, no packed encoding
  remains.

## G3 Driver returns diagnostics; Session outlives compilation

**Context**: `crates/solveig-driver/src/compile.rs`
(`check_project_modules`, `emit_session_diagnostics`, `Compilation`).

Today `check_project_modules` creates a `Session`, prints diagnostics to stderr
via ariadne, returns `Err(String)`, and drops the Session — so retained
artifacts outlive the state that gives their symbols meaning. That is why G1's
globals existed, and it is the LSP blocker.

- `Compilation` owns the `Session` for its lifetime. Checking mutates retained
  state instead of building and dropping it.
- New API shape (names are suggestions; the contract is not):
  - `Compilation::check(&mut self) -> &CheckResult` where `CheckResult` holds
    `diagnostics: Vec<Diagnostic>`, `modules: Vec<CheckedModule>`, and a
    success flag.
  - `Compilation::diagnostics(&self) -> &[Diagnostic]`.
  - Existing `run_project_capture*` keep working, implemented on top.
- The CLI (`crates/solveig/src/main.rs`) becomes the only caller of
  `solveig_report::emit_diagnostics`.
- `Result<_, String>` disappears from the driver's public API: internal errors
  become a `DriverError` enum (project not found, entry missing, IO failure);
  *compilation* failures are expressed as diagnostics plus a failure flag, not
  as error strings.
- Acceptance: `grep -rn "Result<[^>]*, String>" crates/solveig-driver` empty;
  no `emit_diagnostics` call outside the CLI crate; goldens byte-identical
  (the diag golden runner now consumes returned diagnostics and renders them
  with `render_diagnostics_no_color`).

## G4 Interner without leaks

**Context**: `crates/solveig-base/src/symbol.rs`.

`Interner::intern` does `Box::leak` per unique string so that `Session::str`
can return `&'static str`. Fine for a batch process; unacceptable for a
long-running LSP.

- Store strings in an arena owned by the interner (a `Vec<String>` of chunks,
  or `String` blocks with recorded ranges). `Session::str` returns a lifetime
  tied to `&self`, or a `Ref<'_, str>`, or a small `SymbolStr<'a>` wrapper —
  choose one and apply it uniformly.
- Expect a wide but mechanical ripple through pretty-printing. Do it in one
  task so the ripple lands once.
- Acceptance: no `Box::leak` anywhere; a test that interns 100k distinct
  strings, drops the Session, and (under a leak-checking build or simply by
  construction) leaves nothing behind; goldens unchanged.

## G5 No panics on user-triggerable conditions

**Context**: `crates/solveig-lower/src/lowering.rs` (unbound variable, hole,
unbound evidence, dictionary shape), `crates/solveig-vm/src/vm.rs`
(`GlobalSlot::Evaluating => panic!("cyclic global")`), and the full audit
`grep -rn "panic!\|unreachable!" crates | grep -v ICE`.

- Holes reaching lowering are a **user** condition (the program is incomplete):
  the driver must refuse to lower with a proper diagnostic listing hole spans,
  rather than lowering and panicking. Add a golden diag case.
- Cyclic top-level definitions are a **user** condition: produce a
  `RuntimeError` naming the definition, not a panic. Add a golden run case
  asserting the error message.
- Everything else in lowering that indicates a compiler bug keeps `panic!` but
  gains the `ICE:` prefix and a stated invariant.
- Acceptance: every remaining `panic!`/`unreachable!` in `crates/` either is
  inside `#[cfg(test)]` or starts with `ICE:`; two new golden cases pass.

## G6 Type deduplication

**Context**: `crates/solveig-lower/src/lowered_ast.rs`,
`crates/solveig-lower/src/closure_ir.rs`, `crates/solveig-vm/src/bytecode.rs`.

`IRPattern`, `CCPattern` and `BytePattern` are three structurally identical
enums (`Var | Wild | Con | Lit`), two with identical `binder_count`.
`IRCaseArm`/`CCCaseArm` likewise.

- Unify the pattern representation into one type used by all three stages
  (suggested home: `solveig-lower`, re-exported; bytecode's `Box<[…]>` vs
  `Vec<…>` difference is not a reason to duplicate — pick `Vec` unless a
  benchmark says otherwise).
- `IRExpr` vs `CCExpr` stay distinct: they have genuinely different invariants
  (pre/post closure conversion). Do not merge them.
- Seed and then maintain `TYPE_REGISTRY.md` in the same commit: one row per
  concept per stage, with the invariant that distinguishes each.
- Acceptance: one pattern type, one case-arm type; TYPE_REGISTRY.md committed
  and accurate; goldens unchanged.

## G7 File splits and module hygiene

**Context**: `ast.rs` 2448 lines, `vm.rs` 2066, `driver/compile.rs` 1835,
`parser.rs` 1687, `resolve/project.rs` 1277, `exhaustiveness.rs` 1264.

- `solveig-ast/src/ast.rs` → `ids.rs`, `ty.rs`, `kind.rs`, `term.rs`,
  `tables.rs` (TyCon/Ctor/Class/Instance tables), `scheme.rs`, `pretty.rs`.
- `solveig-driver/src/compile.rs` → `compilation.rs` (the `Compilation` type
  and API), `pipeline.rs` (phase orchestration), `builtins.rs`
  (`primitive_builtin_specs`, ~300 lines of data), `show_entry.rs`,
  `hover.rs`, `evidence_dump.rs`.
- `solveig-vm/src/vm.rs` → `vm/mod.rs`, `vm/dispatch.rs`, `vm/call.rs`,
  `vm/gc.rs`, `vm/io.rs` — note Phase I will restructure this further, so keep
  the split shallow and mechanical.
- `resolve/project.rs` → module discovery, module graph, module API
  construction, import filtering.
- `exhaustiveness.rs` → `matrix.rs` (usefulness algorithm), `witness.rs`,
  `env.rs`, `mod.rs`.
- Delete the empty `crates/solveig-check/src/inference/class_elab/` directory;
  delete `base/src/utils/` by moving `span.rs`'s re-export into `lib.rs` and
  `diagnostics.rs` to `crates/solveig-base/src/diagnostics.rs`.
- Fix the `SufraceConstructor` typo (4 uses) → `SurfaceConstructor`.
- Remove unused workspace deps (`slab`, `petgraph`) if genuinely unused.
- Acceptance: no file over ~700 lines in the crates listed; `cargo fmt`/clippy
  clean; goldens unchanged. Purely mechanical — no logic edits in this task.

## G8 Code guide adoption

- Add `[workspace.lints.clippy]` with the lint set from CODE_GUIDE.md §10 and
  fix or justify every resulting warning.
- Replace `HashMap`/`HashSet` with `FxHashMap`/`FxHashSet` in compiler hot
  paths (interner, environments, tables, checker state). Keep `BTreeMap`
  wherever iteration order reaches user-visible output — **audit for this
  explicitly**: any `HashMap` iterated to produce diagnostics, golden output,
  or bytecode ordering is a determinism bug.
- Add module-level `//!` headers (2–5 factual lines) to every non-trivial
  module, and doc comments to public API items of each library crate.
- Add theory citations at: DK subtyping/instantiation, THIH entailment,
  Maranget usefulness, Haskell 2010 fixity resolution, and the do-notation
  desugaring.
- Acceptance: `cargo clippy` clean under the new lint config; every crate's
  `lib.rs` and every module ≥100 lines has a `//!` header.

## G9 Prelude caching [parallel-ok]

**Context**: `check_project_modules` re-parses and re-checks the 562-line
prelude on every invocation, including every test.

- Cache the checked prelude artifacts inside `Compilation` so repeated checks
  in one process reuse them. Do **not** attempt cross-process caching or
  serialization.
- Measure before and after (`cargo test` wall time, and a single-file check),
  record numbers in DECISIONS.md. If the win is under ~20%, revert and record
  that instead — this is an optimization, not a requirement.

## Exit criteria

- No global mutable state in any compiler crate; no `legacy_*`.
- `TyVarId` is an opaque identity; the three G2 tests pass.
- Driver returns diagnostics; CLI is the only renderer; no `Result<_, String>`
  in driver APIs.
- No `Box::leak`; Session is retainable.
- Every non-test `panic!` is `ICE:`-prefixed; holes and cyclic globals produce
  proper diagnostics/errors.
- One pattern type; TYPE_REGISTRY.md exists and is accurate.
- Files split; clippy config in place and clean; module docs present.
- All suites green; golden run output byte-identical to the start of Phase G.
