# Solveig Architecture Review

Review of `lang_experiments` (Solveig) against the ten stated goals: string interning + compiler session, LSP-readiness, simpler typeclasses, unified ariadne-based + LSP-friendly error reporting, saner project structure, VM retention + IO + Cranelift path, numeric/string types, pattern coverage, theory-consistency of core structures, and a checking/elaboration rewrite plan.

---

## 0. What exists today (ground truth)

The pipeline is: `surface` (logos lexer + hand-written recursive-descent parser, chumsky is only used for `SimpleSpan`) → `src/resolver.rs` (name resolution + qualification into dotted strings) → `syntax` (kind inference for data/classes/signatures, then bidirectional Dunfield–Krishnaswami-style check/infer with an ordered algorithmic context, typeclass wanteds/givens, Maranget exhaustiveness, hole reporting) → whole-program merge of all checked modules into one `ResolvedModule` → `class_elab` (whole-program dictionary-passing rewrite that synthesizes dictionary data types, selector functions, and instance dictionaries as ordinary globals with mangled string names) → `lowering` (de Bruijn IR) → `closure_lower` (closure IR) → `runtime` (bytecode compiler + stack VM with mark-sweep heap, tail calls, partial application, thunked globals).

This is a genuinely respectable pipeline. The bidirectional checker with an ordered context is a correct architectural choice, exhaustiveness is already Maranget-style usefulness checking (which is *stronger* than what typechecker-zoo's system-f-omega does), and the VM is thoughtfully engineered (payload store, nullary constructor cache, tail calls, global thunks with cycle detection via `Evaluating`). The problems are almost all in the *connective tissue*: strings as identity, panics as error handling, whole-program stringly-typed linking, and a driver that owns too much semantics.

### Dead code and immediate hygiene issues

- `syntax/src/context.rs` references `core::core_type::Ty`, a module that no longer exists. It is not listed in `syntax/src/lib.rs`, so it's a dead file from an earlier iteration. Delete it.
- `syntax/src/test_inference.rs` is 100% commented out and also references the dead `core_type` API. There are effectively **zero tests in the repository**.
- `surface` depends on `chumsky` (with the `pratt` feature) but only uses `SimpleSpan`. Drop the dependency and define your own span.
- `base/src/lib.rs` exposes `utils::span::Span = Range<usize>` — a bare offset range with no file identity; `FileSpan` bolts a `String` file id on top and is cloned pervasively.
- The root crate `solveig_lang` contains `resolver.rs` (1,244 lines of *language semantics*) and `project.rs` (677 lines mixing filesystem walking, module graph, API construction, and import filtering). The resolver is a compiler pass and does not belong in the CLI binary crate.
- `Cargo.toml` workspace members omit `surface` and `base` (they're path deps but not workspace members), and edition is inconsistent (root: 2021, members: 2024).
- 143 `panic!/unwrap/expect` sites in compiler paths. Resolver panics on ambiguous imports (`panic!("ambiguous imported term")`) — a *user error* that kills the process. Lowering panics on unbound variables. These are fatal for LSP.
- `bytecode.txt`, `profile.json.gz`, `.DS_Store` files are committed.

---

## 1. String interning and a compiler session

Currently there is no interning at all. `surface/src/lexer.rs` even contains a placeholder confirming the intent:

```rust
pub type Symbol = String;
pub fn intern(text: &str) -> Symbol { text.to_string() }
```

Everything downstream is `String`: `TypeExpr::TyVar(String)`, `TermExpr::Var(String)`, `HashMap<String, Scheme>`, and — worst — *qualification by string concatenation*: `format!("{}.{}", module, name)` in the resolver, then `name.split('.').last()` scattered through pretty-printing, `display.rs`, and exhaustiveness to undo it. Fresh type variables are `format!("a^{}", counter)` strings compared by string equality inside the hot subtyping loop. The typeclass elaborator manufactures identity via mangling: `dict$Eq_prelude_builtins_Int`, `eq$sel`, `tc.MkEqDict`, and the VM later resolves `True`/`False` by *searching the constructor table for the string "True"*.

### Recommendation

Introduce a `Session` (or `GlobalCtx`) in `base` that owns:

- A string interner producing `Symbol(u32)` (Copy, Eq, Hash, Ord). Either hand-rolled (index into an arena + `FxHashMap<&str, Symbol>`) or via `lasso`/`string-interner` crate. All identifiers, module names, and field names become `Symbol`.
- A `SourceMap`: `FileId(u32)` → path, source text, and a precomputed line-start index (for byte-offset → line/col conversion, which both ariadne and LSP need).
- Fresh-name generation (`fresh_tyvar() -> TyVarId`) so type variables are numeric IDs, not formatted strings.
- Interned structured names instead of dotted strings: `DefId { module: ModuleId, name: Symbol }` (you already have exactly this shape as `SymbolId { module: ModuleName, name: String }` in `project.rs` — it just needs to become the *universal* identity used by the typechecker, elaborator, and lowering, instead of being flattened to `String` at the resolver boundary).

Threading: pass `&Session` (or `&mut` where interning happens) explicitly through passes. Avoid thread-locals and globals — explicit threading is what makes the LSP story (multiple documents, cancellation, potential parallelism) tractable. The interner can use interior mutability (`RefCell`/lock) so most passes take `&Session`.

Consequences that fall out for free: pretty-printing takes `&Session` and resolves symbols at the edge (no more `split('.')`); `Predicate`, `TypeExpr`, `Scheme` become cheap to hash/compare; the VM stops doing string lookups for `True`/`False` (see §9).

---

## 2. LSP-ready architecture

What blocks an LSP today, in order of severity:

1. **Panics on user errors.** An LSP server must never die on bad input. Ambiguous imports, unknown constructors during lowering, missing kinds — all currently `panic!`.
2. **Fail-fast, single-error behavior.** The parser returns at the *first* error (`parse_module` returns `Result<_, ParseError>` with one error, no recovery), and the typechecker returns `Result<T, TypeError>` — one error per definition body, then bails. An IDE needs error *accumulation* and parse recovery (error nodes in the AST, resynchronization at `;` / top-level keywords).
3. **String file ids + raw byte spans.** LSP wants line/col in UTF-16 code units; ariadne wants byte offsets into a `Source`. A `SourceMap` with `FileId` and line tables serves both.
4. **Whole-program merge.** `merge_checked_modules` concatenates every module into one giant `ResolvedModule`, and typeclass elaboration runs on the merged program. An LSP wants per-module (or per-definition) artifacts so editing one file invalidates only its dependents. You already check modules in dependency order with per-module `TypedModuleApi` — keep that boundary sacred and never merge until *codegen*.
5. **No queryable typed artifacts.** Good news: `TcMetadata { span, inferred_type }` on every elaborated node is exactly what hover/inlay-hints need, and `HoleInfo` (span, expected type, context, suggestions) is a ready-made "typed holes" IDE feature. The problem is `compile.rs` immediately *erases* it (`erase_tc_expr_to_span_expr`, ~120 lines of hand-written boilerplate) because lowering wants a differently-annotated tree. Keep the typed tree as the durable per-module artifact; derive the lowering input from it without destroying it.

### Recommendation

You do **not** need salsa/incremental computation on day one. The realistic LSP v1 is: on change, re-run the front half of the pipeline (parse → resolve → check) for the changed module and its dependents, publish diagnostics, and answer hover/goto-def from the retained per-module typed artifacts. What makes that possible is exactly: no panics, accumulated diagnostics, `FileId`-based spans, per-module artifacts with stable `DefId`s, and a pipeline callable as a library (`solveig-driver` crate) rather than only via the CLI. Design the driver as: `Compilation::check_project(&mut self) -> &Diagnostics` with retained state, and make `main.rs` and the future `solveig-lsp` two thin consumers of it. If you later want fine-grained incrementality, salsa can be retrofitted onto a query-shaped driver far more easily than onto the current merge-everything design.

One thing to decide now because it's expensive to retrofit: **resolver output should preserve spans on every name** (currently resolution produces bare `String`s inside `TermExpr::Var`; the span lives only on the node). For goto-definition you want each resolved reference to carry *which DefId it resolved to*, recorded in a side table `Span -> DefId` per module.

---

## 3. Typeclasses

Current design, concretely: during checking, `TypeChecker` accumulates `Wanted { pred, span, givens }` constraints and solves them against `instance_defs` (structural matching in `class_elab.rs`-style logic duplicated inside `type_infer.rs`). Then, *after all modules are checked and merged*, `class_elab.rs` (1,204 lines) runs a second, independent whole-program pass that: synthesizes a `data EqDict a = MkEqDict (a -> a -> Bool)` per class, a `eq$sel` selector global per method, a `dict$Eq_Int` global per instance, and then **re-walks every typed expression** (`rewrite_expr`, ~290 lines) re-discovering where methods are used, re-resolving evidence by matching `Predicate`s structurally against instance heads, and rewriting call sites — duplicating the solving the typechecker already did.

Compared to the typechecker-zoo type-classes crate (THIH-style qualified types, single-parameter classes + superclasses, elaboration into a core language where dictionaries are first-class and inserted *during* type checking), the differences that matter:

1. **Evidence should be produced by the constraint solver, not rediscovered.** In the zoo (and in GHC), when the checker discharges `Eq Int` it immediately knows the evidence term (`dict_Eq_Int`, or for `Eq [a]` given `Eq a`, an application of the instance function to the given's evidence). Your checker solves wanteds and then throws the derivation away; `class_elab` re-derives it by structural matching, with its own subtle matching code (`match_type_pattern`, `resolve_superclass_evidence_from_given`) that can drift out of sync with the checker's solver. This is the single biggest simplification available: **make the wanted-solver return evidence**, and make elaboration a mechanical insertion of `DictAbs` / `DictApp` guided by that evidence — no second search.
2. **Dictionaries as core-IR constructs, not fake user datatypes with mangled names.** Synthesizing `tc.MkEqDict` as a `DataDefinition` and linking by strings works, but it pollutes the constructor table (they show up in `display.rs` output space, tags, exhaustiveness env) and every link is a stringly-typed liability. Better: extend the elaborated core with explicit `EvVar(EvId)`, dictionary construction, and field projection nodes, and only lower them to plain tuples/records in the lowering pass. (You can keep compiling them to ordinary heap `Data` objects in the VM — the point is that the *identity* is structured until the last moment.)
3. **Instance method checking**: currently each instance method body is checked against the specialized class-method type with the instance context as givens — that part is right and roughly matches the zoo. Keep it, but check it *through the same entry point* as ordinary definitions so evidence generation is uniform.
4. **Scope decision needed** (question for you below): your `Predicate.args: Vec<TypeExpr>` permits multi-parameter classes and your resolver kind-checks class parameters as a list. The zoo restricts to single-parameter classes, which simplifies solving, coherence, and superclass entailment substantially. If MPTCs aren't a near-term goal, restricting to one parameter (while keeping the Vec representation) removes a whole family of edge cases.
5. **Coherence/orphans**: overlapping instances are detected (`TC0014`) at the merged-program level. With per-module compilation you'll need an explicit story (e.g., Haskell-style: instances are always globally exported and orphan instances are warned).
6. Missing but expected soon after: **superclass evidence extraction is currently special-cased** (`resolve_superclass_evidence_from_given`); if dictionaries carry superclass dictionaries as ordinary fields (as the zoo does), extraction is just field projection and the special case disappears. Also consider `default` methods (zoo has them; you don't) and deriving — both much easier on the new evidence architecture.

---

## 4. Unified error reporting

Today there are **four disjoint error channels**:

1. Parser: its own `ParseError { message, offset }`, rendered directly to an ariadne string in `parser::render_errors` (with color, first error only, span always 1 byte wide).
2. Type errors: structured `TypeError` enum in `base`, converted `to_diagnostic()` → `CompilerDiagnostic` → ariadne in `emit_diagnostic`. This is the good channel — keep its shape.
3. Kind errors: `KindError` enum in `signature_infer` with **no spans at all**, stringified somewhere up the stack.
4. Driver/resolver/lowering: `Result<_, String>` with `format!` messages, or `panic!`.

`CompilerDiagnostic { code, message, labels(primary/secondary), notes }` is already the right LSP-shaped structure — it maps 1:1 onto `lsp_types::Diagnostic` (code → code, message → message, primary label → range, secondary labels → relatedInformation, notes → message suffix or related info). What's needed:

- Add `severity` (Error/Warning/Note) — exhaustiveness and unused-import class checks will want warnings.
- Every error type in the compiler (`ParseError`, `KindError`, resolver errors — which must become a real `ResolveError` enum instead of panics, and lowering ICEs) implements `IntoDiagnostic` (or `Diagnose`) producing `CompilerDiagnostic`.
- A single `DiagnosticSink` collected in the `Session`/driver: passes push diagnostics and *continue where possible*; the driver decides at phase boundaries whether to proceed. CLI backend renders the sink via ariadne against the `SourceMap`; LSP backend converts the same sink to `publishDiagnostics`. Rendering (ariadne) becomes a *backend* concern living in one module — passes never call ariadne.
- Error codes: you already have `TC0001..TC0016`. Extend the convention across phases (`PARSE…`, `RES…`, `KIND…`, `TC…`) and consider a `--explain`-style doc comment per code; codes also feed LSP's `code` field.
- `FileSpan { file_id: String }` → `FileSpan { file: FileId, range: TextRange }` per §1.

The `TypeError::to_diagnostic` module is currently 650 lines with three near-duplicated match arms per variant (`to_diagnostic`, `primary_labels_for_context`, `notes_for_context`). Restructure so each variant is described once (a small `DiagnosticParts` per variant) and the `InstanceMethodTypeMismatch` wrapping composes parts generically.

---

## 5. Project architecture

Target crate layout (renames are cosmetic but the *responsibility* moves are not):

```
crates/
  solveig-base       Session, interner, Symbol, FileId, SourceMap, spans,
                     Diagnostic + sink (no ariadne here)
  solveig-report     ariadne rendering of diagnostics (CLI backend)
  solveig-syntax     lexer, parser (recovering), surface AST  [today: surface]
  solveig-ast        core language: Ty, Kind, Term, Pattern, decls [today: core]
  solveig-resolve    name resolution, module graph, module APIs
                     [today: src/resolver.rs + half of src/project.rs]
  solveig-check      kind inference, bidirectional checker, constraint/evidence
                     solver, exhaustiveness, holes  [today: syntax]
  solveig-elab       dictionary elaboration guided by evidence [today: class_elab]
  solveig-lower      IR + closure conversion  [today: lowering]
  solveig-vm         bytecode + VM + heap      [today: runtime]
  solveig-codegen    (future) cranelift backend
  solveig-driver     Compilation: orchestration, per-module artifacts, entry API
  solveig            CLI binary (thin)
  solveig-lsp        (future) tower-lsp server over solveig-driver
```

Notes: the crate currently named `syntax` doing *type inference* and the one named `surface` doing syntax is actively confusing — rename. Split `type_infer.rs` (2,292 lines) into `check.rs` (checking mode), `infer.rs` (synthesis mode), `subtype.rs` (subtyping + instantiation), `constraints.rs` (wanteds/givens/evidence), `patterns.rs` (pattern typing), `env.rs`, keeping each file at one concern. Same for `class_elab.rs` (mangling/naming, dict synthesis, evidence application, entry pass) and `resolver.rs` (term/type/class reference resolution, predicate canonicalization, definition resolution). Make `surface`'s spans your own type, delete chumsky. Fix workspace membership and unify edition = 2024.

`src/project.rs` splits into: module discovery/loading (driver), module graph + topo order (resolve), and `ModuleApi`/`TypedModuleApi` (resolve/check outputs). The prelude embedding (`include_str!`) can stay, but prelude specialness should be data ("modules implicitly imported"), not code paths.

---

## 6. VM, IO, and the Cranelift future

Keeping the VM for the REPL while adding a Cranelift AOT backend is a sound plan, and your IR stack is already almost shaped for it: `CCProgram` (closure-converted, de Bruijn/slot-indexed, known-call optimization) is a reasonable shared source for both backends. Concretely: keep **closure IR as the backend-neutral contract**; bytecode lowering and Cranelift lowering are two consumers. Consider migrating closure IR to A-normal form (every argument is atomic, explicit lets) before adding Cranelift — ANF makes Cranelift lowering, and later Perceus, dramatically simpler, and the bytecode compiler also gets simpler.

**IO**: the language currently has *no* IO — `main`'s value is rendered by `display.rs` heuristics (which sniff Church-ish nats/lists/pairs by constructor *name*). Minimum viable, theory-respecting design:

- Type-level: an abstract `IO a` type constructor owned by the compiler. Whether you surface it monadically (`bind`/`pure`, later `do`-notation) or as a direct-style effectful function type is a language-design decision — see questions. Given "practical compiled language," monadic `IO` with builtin `pure`/`bind` and primitives is the lowest-risk, well-trodden path, and works identically on VM and Cranelift.
- Runtime-level: a `Builtin`/`ForeignCall` node in closure IR + a `CallBuiltin(BuiltinId)` VM instruction dispatching to a table of native Rust functions (`print_line`, `read_line`, `get_args`, file ops...). Under Cranelift these become calls into the same runtime support library. This mechanism also fixes an existing wart: primitives like arithmetic-on-other-types, string ops, and conversion functions all want this hook.
- Represent `IO a` at runtime as a thunk/closure executed by the runtime (`main : IO Unit` ⇒ VM evaluates the value then *runs* it), which keeps purity semantics honest and works with your existing globals-as-thunks machinery.

**Cranelift + GC vs Perceus** — direct answer to "is Perceus possible":

Yes, Perceus is possible for Solveig — it was designed for exactly this shape of language (strict, functional, immutable data, closures; Koka is the reference). But be clear about what it requires: (a) an ownership-disciplined ANF IR with a pass inserting `dup`/`drop` and reuse analysis, (b) *no tracing GC at all* — Perceus **replaces** the GC with compile-time reference counting; you cannot meaningfully run "Cranelift with GC or with Perceus" as a toggle over the same heap, because the heap object model differs (refcount word + reuse vs. mark bits + tracing), and (c) handling of reference cycles (immutable data without mutation can't form cycles, so if you never add mutable references you're safe; if you add `Ref`/mutation later, you need a cycle story). Practical ordering: Cranelift v1 with a simple conservative or shadow-stack precise tracing GC (your current mark-sweep heap logic ports over as a starting point), get the backend correct, *then* evaluate a Perceus branch on the ANF IR once it exists. Doing Perceus first couples backend bring-up with a research-grade memory-management pass. Note also: the current VM's `Value` being `Copy` and the `PayloadStore` arena are VM-internal choices; the Cranelift runtime will want its own object layout regardless.

Also worth fixing in the runtime regardless: `find_bool_tag(...,"True")` (string-based Bool discovery), `Trap` panicking instead of a runtime error result, and `display.rs` guessing structure by constructor name — once typeclasses stabilize, `main`'s output should go through a `Show`-class-derived path or a structured printer keyed by real constructor identity.

---

## 7. Numeric and string types

Current state: `Literal::Int(i64)` is the only literal; `Int` is declared in the prelude as `data Int = MkInt` (a lie — the constructor is fake and the checker hardcodes `TyCon("prelude.builtins.Int")`); operators `+ - * / % < > <= >= ==` are *monomorphically Int* in the checker (`solve_binary_operator_inference` forces both sides to Int), and `==` bypasses the `Eq` class entirely, coexisting awkwardly with `eq`. There are no floats, chars, or strings anywhere (no string tokens in the lexer, no heap representation).

Recommendation:

- Make `Int`, `Float`, `Char`, `String`, `Bool` *compiler-known primitive type constructors* registered in the initial environment with proper kinds — not fake `data` declarations. `Bool` can remain a real ADT (it needs constructors for pattern matching) but should be defined by the compiler with known tags so the VM stops searching by name; `Int`/`Float`/`Char`/`String` are abstract primitives.
- Lexer/parser: float literals, char literals with escapes, string literals with escapes; decide on negative-literal handling in patterns.
- `Literal` becomes `Int(i64) | Float(f64) | Char(char) | Str(Symbol or index)`; float pattern-matching either forbidden or warned (exhaustiveness treats Float like Int: open type).
- Operators: the clean endgame is class-based (`Num`, `Eq`, `Ord` with `==`, `<` as methods/sugar for them), which your typeclass machinery can already support and which resolves the `==` vs `eq` duplication. If you want to defer that, an acceptable intermediate is *ad-hoc overloading over the closed set {Int, Float}* resolved at check time — but decide now, because it affects the checker rewrite (§10). Div-by-zero and Int overflow semantics need decisions (trap vs wrap).
- VM: `Value::Float(f64)` fits in the existing `Value` (stays `Copy`); strings need a new heap object backed by a byte arena (your `PayloadStore` pattern extends naturally to a `Vec<u8>` store), immutable UTF-8, with builtins (`length`, `append`, `substring`/slicing, `toString` for numbers) via the `CallBuiltin` mechanism from §6. String equality/ordering/hash as builtins; `Show`/`Eq`/`Ord` instances for primitives then wrap builtins.
- Interning caution: *user string literals* can go in a per-program constant pool, but do not conflate them with the identifier interner in the Session (different lifetimes and different backends care about them).

## 8. Pattern coverage

Your exhaustiveness checker (`exhaustiveness.rs`) is Maranget-style usefulness on a pattern matrix with witness generation (up to 3 missing examples) — this is *more sophisticated and more correct* than typechecker-zoo's system-f-omega coverage checking, which enumerates constructors of the scrutinee's datatype per column. Do not downgrade it. What's actually inconsistent/hacky and worth aligning:

- **It reconstructs datatype structure from constructor arrow types.** `ConstructorEnv::from_constructor_types` takes `HashMap<String, TypeExpr>` and re-derives, per constructor, its field types and result type by peeling arrows (`constructor_shape`, `match_type_template`, `strip_type_prefixes`). The zoo consults the *data declaration environment* directly. You have `DataDefinition { constructors, ty_params, .. }` — pass a real `DataEnv: TyConId -> DataDefinition` into the checker and delete the arrow-reverse-engineering. This also fixes fragility around qualified/forall-wrapped constructor types.
- **Redundancy/unreachable-arm warnings are missing.** Usefulness gives them for free: arm *i* is redundant iff its row is not useful w.r.t. rows `0..i`. This needs the warning severity from §4. (Also note `useful` currently ignores literal patterns' complement subtleties for Int — Int is treated as open, correct — but once `Bool`-like small types and `Char` exist, ensure the "complete signature" logic keys off the real `DataEnv`.)
- **Or-patterns / guards**: not in the language yet; if planned, the matrix algorithm extends naturally — decide before the rewrite so `Pat` is shaped for it.
- **Integration point**: coverage runs inside checking (good — it has the inferred scrutinee type). Keep it there but report through the sink as (configurable) error-or-warning rather than a hard `TcResult` failure, so checking of other definitions continues.

## 9. Theory-consistency of core structures

Where the representation diverges from the theory it implements:

- **`TypeExpr::Qualified` is a type former.** In qualified-type theory (Jones), the grammar is stratified: monotypes τ contain no `⇒`; qualified types ρ = π̄ ⇒ τ sit *only* under the quantifiers of a scheme σ = ∀ᾱ. ρ. Making `Qualified` a `TypeExpr` constructor allows `(Eq a => a) -> b` and forces defensive `peel_qualified` calls and the two subtyping cases that just skip through `Qualified` (which silently *drops predicates* during subtyping — a soundness smell). Since you already have `Scheme { quantifiers, predicates, ty }`, remove `Qualified` (and ideally `TyForAll`, unless you're committed to first-class higher-rank types — see questions) from the monotype grammar and let `Scheme` be the only place predicates and quantifiers live. If higher-rank stays, keep `TyForAll` but still ban `Qualified` under arrows initially.
- **Two-level naming collapsed into strings**: universals, existentials, constructors, and globals are all `String` distinguished by convention (`a^7` for evars). Represent them as distinct ID types (`TyVarId`, `EvarId`, `TyConId`, `DefId`) — this is the interning work of §1 but it's also a *theory* fix: α-equivalence, occurs checks, and context lookups become structural instead of string-conventional. `occurs_check(var_name: String)` treating `TyVar` and `TyExVar` uniformly is exactly the kind of bug surface this removes.
- **`Kind::Var(String)`** — kind metavariables live in the same enum as solved kinds and are defaulted by convention. Fine pragmatically; at minimum make kind metas a distinct constructor (`Kind::Meta(KindMetaId)`) and document defaulting-to-`*`.
- **`data Int = MkInt`** — a fake constructor for a primitive type is theory-inconsistent and shows up in the constructor tag space. Primitive types per §7.
- **Bool discovery by string in the VM** and **`display.rs` structure-sniffing by constructor name** — runtime semantics keyed on user-visible names; both should key on compiler-assigned tags carried through `constructor_arities` (which itself should become a proper `ConstructorTable` with `DefId`s, not `Vec<(String, u16, u16)>` with linear search).
- **The elaborated core is not explicit enough.** After checking you have a System-F-ish tree (`TyAbs`/`TyApp` exist) but evidence is *not* in the tree — it's re-invented later (§3). The theory-clean target: elaboration produces a core where every ∀ becomes `TyAbs`, every constraint becomes an explicit evidence lambda, every instantiation an explicit application. Then `class_elab` is renamed to what it should be: a *desugaring of evidence into data*, not a second inference pass.
- **`ExprNode<T, A>` with the `<A, P>` split** (different annotations for expressions vs patterns) forced `erase_tc_expr_to_span_expr`'s 120 lines of boilerplate. Either write a generic `map_anno` traversal once, or (cleaner) give each IR its own concrete annotated node type and one explicit conversion.

## 10. Checking/elaboration rewrite plan (shape)

The checker's core (bidirectional + ordered context + DK instantiation) is sound; the rewrite is a *restructuring*, not an algorithm change:

**Phase A — mechanical substrate (no behavior change):** Session/interner/FileId/SourceMap; IDs replace strings throughout core AST; diagnostics sink + `ResolveError`/`KindError` get spans; delete dead code; split files per §5; golden tests locked in *first* (see below).

**Phase B — representation fixes:** stratify types (drop `Qualified` from monotypes; `Scheme` is the sole scheme form); primitive types replace fake data; `DataEnv`/`ClassEnv`/`InstanceEnv` as proper structs replacing loose `HashMap<String,_>` fields on `TypeChecker`; pattern coverage consumes `DataEnv`.

**Phase C — evidence-producing solver:** `Wanted` solving returns `Evidence` terms (instance ref + recursive evidence args + superclass projections); checker inserts `EvAbs`/`EvApp` into the elaborated core at generalization/instantiation points; `class_elab`'s rewrite pass is deleted and replaced by a small "evidence → dictionaries" desugaring in lowering. Instance methods, selectors, and defaults all flow through the same path.

**Phase D — language surface:** numeric/string literals + primitives + builtins mechanism + IO type + `print`/`readLine`; operator story (class-based or closed overloading per your answer).

**Phase E — backends:** ANF-ify closure IR; `CallBuiltin`; then Cranelift crate with tracing GC; Perceus evaluated afterward as a branch.

Each phase ends with the full example suite (`example_project`, including the tc stress tests) byte-identical in output — that's the regression harness.

### Tests worth having (the "don't ever break this" set)

1. **Golden end-to-end runs**: every `example_project/src/*.sv` compiled and executed, stdout compared to committed `.expected` files (nQueens count, sorted outputs, sudoku solution, brainfuck output, all tc tests). This is the single highest-value suite and it exercises parser→VM.
2. **Golden diagnostics**: a directory of intentionally-wrong programs, each with committed rendered-diagnostic output (code + spans, colors stripped). Locks error UX and codes (TC0001–TC0016 + new ones). LSP later reuses the same fixtures asserting structured `Diagnostic` values.
3. **Checker unit tests at the API level**: infer the type of a definition, assert against pretty-printed scheme (`map : ∀ a b. (a -> b) -> List a -> List b`), including higher-rank annotations, instance-context givens, superclass entailment, and the specific regressions the code comments hint at (class-name canonicalization leaks, `import M(BoundedLike)` retaining superclasses).
4. **Exhaustiveness table tests**: (type, arms) → exhaustive?/missing-witnesses, including nested constructors, literals-with-wildcard, and (new) redundancy warnings.
5. **Evidence/elaboration invariant tests** (post-Phase C): elaborated core is well-typed under a small core linter (every `EvApp` matches a predicate; no free evars after zonking; no `TyExVar` survives into lowering). A `--verify-core` debug flag running the linter after every pass is the cheapest "LLM guardrail" you can buy.
6. **VM micro-tests**: tail-call depth (loop 10^7 iterations in constant stack), partial application/PAP behavior, GC stress (allocate/drop cycles across GC threshold), global thunk cycle detection.
7. **Property tests (later)**: parser round-trip via a pretty-printer; "well-typed programs don't Trap."

---

## Open questions (answers change the plan)

Collected in the chat message accompanying this document.
