# DECISIONS.md — historical append-only log through Decision #176

> **Frozen historical record.** Decisions after #176 live as individual ADRs
> under `plan_v3/decisions/` and are indexed by
> `plan_v3/decisions/INDEX.md`. Never edit or append to this file.

Purpose: every deviation from the plan, every surprising discovery, every
choice the plan left open, gets a numbered entry here. Entries are never
edited after the fact (append corrections as new entries). The owner reads
this file to audit the work.

Entry format:
```
## #<n> — <date> — <task id> — <one-line title>
Context: what was found / what the plan left open
Decision: what was chosen (or OPEN QUESTION: what the owner must decide)
Consequences: code affected, tests affected, follow-ups
```

---

## #1 — (seeded from review) — pre-existing latent issues, DO NOT silently fix
These were observed during the architecture review. Fix them only in the
task that owns them; if encountered earlier, leave behavior as-is:
- `occurs_check`/`substitute` in core/src/ast.rs treat `TyVar` and `TyExVar`
  uniformly (string-conflated). Owned by B1.
- Subtyping silently skips `Qualified` on either side (drops predicates).
  Owned by B2.
- Resolver panics on ambiguous imports; lowering panics on unbound names.
  Owned by A4 (resolver) / stays ICE with message (lowering — by the time
  lowering runs, unbound names are compiler bugs).
- VM discovers True/False by string search over the constructor table; Bool
  literals in `bool_type()` hardcode "prelude.builtins.Bool". Owned by
  B3/B4.
- `display.rs` guesses nat/list/pair structure from constructor names.
  Owned by B4 (id-based) and D7 (deleted).
- `data Int = MkInt` in prelude is a fake constructor for a primitive.
  Owned by B3.
- `==` is monomorphic-Int in the checker AND `Eq.eq` exists in the prelude —
  two equality systems. Owned by D5.
- Parse errors: first-error-only, 1-byte spans. Owned by A3.
- KindError has no spans. Owned by A5.
- surface depends on chumsky only for SimpleSpan. Owned by 0.1.
- syntax/src/context.rs and test_inference.rs are dead. Owned by 0.1.
- `merge_checked_modules` merges the whole program before class elaboration.
  Owned by C3/C5.
- 143 panic/unwrap/expect sites; audit owned per-phase (A: resolve/driver,
  B: check, C: elab, D/E: runtime paths get RuntimeError).

## #2 — (seeded) — open items intentionally deferred (owner-approved scope)
- Num-polymorphic literals (Haskell `fromInteger`): deferred; literals are
  monomorphic (D2).
- `do`-notation: implemented as owner-approved pre-E work (D9, see #32).
- Constructor operators (`:+:`), backtick infix, operator sections:
  deferred (D4 notes).
- Specialization/inlining to recover dictionary-free Int arithmetic:
  deferred (D5 note).
- Multi-parameter type classes: out of scope (locked decision #2).
- Perceus: notes doc only (E5).
- Incremental compilation / salsa: out of scope (locked decision #6).
- Mutable references/arrays: out of scope (locked decision #7).

(new entries below)

## #3 — 2026-07-23 — 0.1 — OPEN QUESTION: pre-existing clippy failure blocks global gate
Context: `cargo build --workspace`, `cargo test --workspace`, and the
`example_project` stdout comparison pass after the 0.1 workspace-hygiene edits.
However, `cargo clippy --workspace` fails in untouched runtime code:
`runtime/src/heap.rs` reserves a vector and then calls `set_len`, triggering
Clippy's denied `clippy::uninit_vec` lint. The runtime crate was already a
workspace member before 0.1, so this is not caused by adding `base`/`surface`
to the workspace.
Decision: OPEN QUESTION: should the executor fix this existing runtime/clippy
debt now as a prerequisite for the global lint gate, or should the rebuild plan
explicitly schedule/grandfather current clippy debt before requiring
`cargo clippy --workspace` to pass?
Consequences: 0.1 is left BLOCKED rather than silently changing runtime heap
behavior outside its owning task. No DECISIONS entry is needed for the
mechanical `Range<usize>` span alias because Phase 0 explicitly allowed that
minimal choice.

## #4 — 2026-07-23 — 0.1 — Owner authorized clippy blocker fix
Context: The owner committed the initial 0.1 blocked state and explicitly
authorized proceeding on the pre-existing clippy blocker recorded in #3.
Decision: Fix the denied `clippy::uninit_vec` lint in
`runtime/src/heap.rs::PayloadStore::reserve_span` by replacing `Vec::reserve`
+ unsafe `set_len` with `Vec::resize(..., Value::Unit)`. The payload range is
still immediately filled by existing allocation callers before use; the change
only removes uninitialized vector contents.
Consequences: `cargo clippy --workspace` now exits successfully. Existing
advisory clippy warnings remain and are not fixed as part of 0.1 because they
belong to broader cleanup tasks.

## #5 — 2026-07-23 — 0.3 — `runStressTestTwo` overflows when forced
Context: While seeding the `stress_two` golden run case, using
`runStressTestTwo` as `main` panicked in the VM with
`attempt to multiply with overflow`. The original demo binds this value only
inside a result-discarding example group, so the behavior was not previously
visible in the captured `example_project` stdout.
Decision: Do not change runtime overflow semantics in 0.3. The golden
`stress_two` case instead imports and evaluates `benchPipeline`, a deterministic
exported component from the same module that terminates and exercises the
pipeline/list path.
Consequences: The golden run suite stays green and behavior-preserving for
terminating examples. The overflow remains logged in PROGRESS.md Backlog for a
future owner decision: wrap, user-facing RuntimeError/trap, or internal ICE.

## #6 — 2026-07-23 — 0.4 — Diagnostics goldens capture the CLI
Context: Type diagnostics currently call ariadne through
`emit_type_errors(...).eprint(...)` inside the compiler pipeline, while parse
and project-loading failures are returned as strings. Re-plumbing type errors
into `run_project_capture` in Phase 0 would change behavior that this phase is
supposed to pin.
Decision: The diagnostics golden runner executes the built `solveig_lang` CLI
and captures its stdout/stderr via `Command::output`. The harness strips ANSI
escape codes and normalizes the absolute workspace path to `$WORKSPACE` before
comparison.
Consequences: The suite pins today's user-visible CLI diagnostics, including
the trailing `type error` line after typechecker failures, without modifying
compiler behavior. Phase A's DiagnosticSink work still owns replacing direct
ariadne emission with structured diagnostics.

## #7 — 2026-07-23 — 0.4 — Cyclic import diagnostic order is nondeterministic
Context: The cyclic import fixture alternated between
`cyclic module imports: other -> main` and
`cyclic module imports: main -> other` across runs because module graph
construction iterates a `HashMap` before Tarjan SCC reporting.
Decision: The diagnostics golden runner canonicalizes only lines beginning
with `cyclic module imports: ` by sorting the listed module names after capture.
The compiler diagnostic itself is unchanged.
Consequences: The golden suite remains stable while still pinning that a cycle
is reported. Future structured diagnostics should make module-cycle ordering
deterministic directly in the driver/resolver.

## #8 — 2026-07-23 — 0.5 — Temporary checked-scheme library hook
Context: The 0.5 type golden suite needs to resolve and check a fixture module
without lowering or running it. Today's checked module artifacts are produced
inside the root crate's private compile pipeline and are not otherwise exposed
to integration tests.
Decision: Add `checked_project_schemes(root)` to the root library as a narrow
temporary API that runs project loading, resolution, and checking, then returns
a stable `BTreeMap` of fully qualified top-level names to `Scheme::pretty()`.
Consequences: The type golden test can pin checker output without reaching
through private modules or changing CLI/runtime behavior. Phase A's driver API
should absorb or replace this hook when checked artifacts become first-class.

## #9 — 2026-07-23 — A1 — Dependency-free session interner
Context: A1 left the interner implementation open (`lasso` or hand-rolled) and
required the choice to be recorded. The current task also cannot thread the new
`FileId` spans through the checker yet because A3 owns parser/span threading.
Decision: Use a hand-rolled interner in `base`: `Symbol(u32)`, a dense vector
of interned `&'static str`, and a standard-library `HashMap<&'static str,
Symbol>`. Strings are leaked for the process/session lifetime so
`Session::str(&self, Symbol) -> &str` remains possible behind interior
mutability without adding a dependency. The old string-keyed diagnostic span
is renamed to `LegacyFileSpan` as a temporary pre-A2 bridge; the canonical
public `FileSpan` is now the new `FileId` + `Span` pair.
Consequences: No new dependency is added. A2/A3 should move diagnostics and
syntax onto the canonical `FileSpan`/`SourceMap` path and then delete
`LegacyFileSpan`.

## #10 — 2026-07-23 — A5 — Contextual kind spans and dependency-aware gates
Context: A5 requires `KindError` diagnostics to carry spans. The resolver has
surface spans at signatures, data definitions, constructors, classes, and
instances, but the lowered core `TypeExpr` currently does not retain per-node
surface spans, so attaching the exact offending subtype would require a larger
AST/plumbing change.
Decision: `KindError` variants carry an attachable `FileSpan`; kind
inferencers construct span-less structured errors internally, and the resolver
attaches the nearest available source context before diagnostics are emitted.
Signature kind errors use the signature type span, data parameter/tycon errors
use the data definition span, data field errors use the constructor span, and
class/instance kind errors use the enclosing definition span.
The driver now pushes parse/resolve/kind/type/hole diagnostics into the
session and emits once at gates. Because resolution/type checking still needs
typed APIs from checked imports, the module gate remains dependency-aware:
independent modules continue after a failure, while modules importing a failed
module are skipped to avoid cascades.
Consequences: User-facing kind failures now render as diagnostics with useful
source locations, and independent modules can report multiple errors in one
run. Fully precise subtype spans remain a future improvement tied to retaining
surface spans in typed/core type nodes.

## #11 — 2026-07-23 — A7 — OPEN QUESTION: Phase A panic audit still has non-ICE checker sites
Context: A7's mechanical file split passed the workspace checks, but the Phase A
exit audit still finds remaining non-ICE `panic!`/`unwrap`/`expect` sites in
`solveig-check`, especially type inference, class elaboration, kind inference,
and internal context helpers. Resolver and driver sites are mostly already
marked as ICE invariants. A7 explicitly owns file movement only and says "No
logic changes", so silently changing these paths inside the split would make
the task harder to review.
Decision: OPEN QUESTION: do a dedicated Phase A exit-audit cleanup before B1.
Each remaining checker/class-elaboration site should be classified as either a
user-triggerable path to convert into diagnostics or a true internal invariant
to mark with an `ICE:` panic/expect message.
Consequences: The A7 split itself is complete and green, but Phase B should not
start until this audit is resolved.

## #12 — 2026-07-23 — Phase A exit audit — Resolve non-ICE checker audit
Context: The Phase A exit criteria require zero user-triggerable panics in
resolve/check/driver and require remaining panic/expect sites to state an
`ICE:` invariant. The A7 follow-up found both true internal invariants without
`ICE:` labels and three checker `todo!` paths.
Decision: Convert the instantiation fallback `todo!` paths into ordinary
subtyping failure (`Err(())`), allowing the existing subtype mismatch
diagnostic to report them at the caller's origin span. Convert constructor
arrow-forcing failure into the existing `ConstructorNotApplicable` diagnostic
using the pattern span. Convert the missing case-result existential panic into
the existing `MissingCaseResultExistential` diagnostic. Mark the remaining
checker/class-elaboration/kind-inference unwraps and panics as ICE invariants.
Consequences: The strict audit grep over `solveig-check`, `solveig-resolve`,
`solveig-driver`, and `src` finds no raw `.unwrap()`, no
`todo!`/`unimplemented!`, and no non-ICE panic/expect messages. Golden outputs
remain unchanged because the converted paths are not exercised by current
fixtures.

## #13 — 2026-07-23 — B1 — Existential occurs check uses EvarId only
Context: Before B1's typed identity migration, `TypeExpr::TyExVar(String)` and
`TypeExpr::TyVar(String)` shared the same string payload shape, and
`occurs_check` matched both variants by text. That conflated generated
existentials with user-facing universal names whenever the strings happened to
coincide.
Decision: Change `TypeExpr::TyExVar` to store `EvarId` and change
`occurs_check` to accept an `EvarId` and match only `TyExVar(EvarId)`.
Universal-name substitution remains separate through `substitute`, while
existential replacement uses `substitute_evar`.
Consequences: The checker no longer compares or decodes existential identity
through strings. Legacy `a^n` formatting remains only for pretty output and
diagnostic text until final B1 pretty-printing/table work replaces the bridge.

## #14 — 2026-07-23 — B1 — Runtime constructor display names come from lowering metadata
Context: B1 required runtime constructor metadata to stop carrying string
identity and to stop using legacy constructor-name decoding for display. The
plan sketched `CtorInfo { ctor, tag, arity }` plus a display-time Session/table
lookup, but the lower/VM boundary currently has no `Session` or compiler
identity-table view.
Decision: Keep constructor identity in runtime metadata as `CtorId` plus
`tag`/`arity`, and add full/short display names copied from `CtorTable` at
lowering time. These strings are display/compatibility metadata only; semantic
constructor identity stays keyed by `CtorId` and runtime tags. Leave VM Bool
discovery and nat/list/pair sniffing string-based for B4, where they are
explicitly owned.
Consequences: `solveig-lower` and `solveig-vm` no longer call
`ctor_display_name` or split qualified constructor strings. B4 still owns
making `BoolCache` and display heuristics id-based.

## #15 — 2026-07-24 — B2 — Qualified helper remains as a constructor shim
Context: B2 removes `Qualified` as a core `TypeExpr` variant, but the surface
grammar still has `SurfaceTy::Qualified`, and many resolver/checker callers
already use `TypeExpr::make_qualified` as the abstraction boundary for
building constrained annotation fragments.
Decision: Keep `TypeExpr::make_qualified` temporarily as a compatibility
constructor helper, but make it build the new scheme-shaped
`TyForAll(Vec::new(), predicates, body)` representation. Delete
`peel_qualified` and all `TypeExpr::Qualified` matches, so there is no
ordinary qualified type node left in the core AST.
Consequences: B2 audits should treat `SurfaceTy::Qualified` and
`TypeExpr::make_qualified` as expected parser/resolver compatibility names,
not as remaining core `Qualified` type-former debt.

## #16 — 2026-07-24 — B3 — Primitive identities live in AST, exported through prelude APIs
Context: The B3 plan describes `PrimTys` as session-scoped state, but the
current crate graph has `solveig-base::Session` below `solveig-ast`; moving
`TyConId`/`CtorId`-typed primitive fields into `Session` would introduce a
dependency cycle or force a larger crate split.
Decision: Define the fixed primitive identity set in `solveig-ast` as
`PRIM_TYS` plus compiler-name helpers. Treat this as session-stable compiler
identity for now. The driver seeds only `prelude.builtins`' module API with
the compiler-owned exported names; `BuiltinApi` carries `DefId -> TyConId` and
`DefId -> CtorId` maps for the resolver, but it does not globally shadow
ordinary name lookup.
Consequences: `Int`, `Float`, `Char`, `String`, `IO`, `Bool`, `True`, and
`False` resolve through the prelude module API like normal user-visible
prelude exports, while typechecker literals/operators and exhaustiveness use
the same fixed IDs directly. Moving `PrimTys` onto `Session` remains possible
only after a future crate-boundary cleanup; B3 is complete without changing
`solveig-base`.

## #17 — 2026-07-24 — B4 — Nat display heuristic remains a legacy compatibility path
Context: B4 requires display's prelude `List`/`Pair` structure sniffing to key
off real constructor identity, and those constructors have stable prelude
`CtorId`s. The existing Nat pretty-printer recognizes user-defined `Z`/`S` by
short display name, but Solveig has no compiler-known Nat type or constructor
identity in the plan.
Decision: Move `List` and `Pair` display to `CtorId`-derived runtime roles and
leave only the Nat `Z`/`S` pretty-printer on the legacy short-name heuristic
for behavior compatibility. Do not invent compiler Nat identities or a
structural Nat detector in B4.
Consequences: Golden output stays byte-identical, prelude list/pair display no
longer depends on constructor names, and user-defined constructors named
`MkPair`, `Nil`, or `Cons` are no longer misidentified as prelude structures.
The remaining Nat compatibility heuristic is explicitly owned by D7/D8's
`Show`/display cleanup.

## #18 — 2026-07-24 — B6 — Generic AST annotation mapping instead of concrete CoreExpr
Context: B6 allowed either a generic `map_anno`/visitor for
`TermExprNode<A,P>` or a concrete `CoreExpr` node with span/type metadata,
with the concrete type recommended. The existing AST and lowerer are already
generic over expression and pattern annotations, and lowering can consume the
checked tree directly after deriving a span-only view.
Decision: Add consuming `map_anno` helpers for expressions, patterns, case
arms, term definitions, modules, and instance definitions. Use those helpers
at the imported-instance lowering boundary, and keep
`CheckedModule = ResolvedModule<TcMetadata, Span>` as the retained typed core
for B6 rather than introducing a parallel concrete core node.
Consequences: The driver-specific checked-to-span erasure boilerplate is
deleted, `Compilation` can retain checked modules and serve hover from their
typed trees, and Phase C can still introduce a more explicit evidence-bearing
core once evidence terms land.

## #19 — 2026-07-24 — C3 — Dictionary projection lowers through existing case IR
Context: C3 requires `EvSuper` and class-method dispatch to project fields
from runtime dictionaries. The phase plan allowed either adding a dedicated
`Proj { tuple, index }` IR/closure/bytecode node or reusing a single-arm
`Case`; it preferred reusing `Case` if practical.
Decision: Reuse `Case` for dictionary field projection. Lowering synthesizes
a single-arm case whose pattern matches the dictionary constructor, binds only
the selected field, and wildcards the rest. Dictionary constructors are
lowering-owned runtime constructors, so this does not reintroduce fake
user-visible data definitions or selector globals.
Consequences: C3 avoids new IR, closure IR, bytecode, and VM instructions.
Projection semantics are implemented by existing pattern matching and can
still be replaced by a dedicated projection node later if profiling justifies
it.

## #20 — 2026-07-24 — C3 — Instance IDs and superclass evidence are checked-core facts
Context: C1 evidence used `Ev::Inst(InstanceId, ...)`, but instance tables were
previously constructed from local/imported vectors, making IDs order-dependent
once C3 lowers a merged program. C3 also needs superclass dictionary fields
for each runtime instance dictionary, while the checker previously validated
superclass obligations and discarded the evidence.
Decision: Stamp stable `InstanceId`s in the frontend before checking each
resolved module, preserve those IDs through typed module APIs and checked
modules, and make `InstanceTable::from_definitions` preserve definition IDs
instead of allocating by vector position. Checked instance definitions also
retain the fresh evidence variables for their instance context and the solved
evidence for each superclass field. Lowering consumes those facts directly.
Consequences: `Ev::Inst` remains valid after module merge and dictionary
lowering does not re-run instance search or pattern matching. The checked core
now carries enough evidence metadata for C3 dictionary construction while
leaving later C5 per-module checking audits free to change merge boundaries
without changing evidence identity again.

## #21 — 2026-07-24 — C4 — Core span linting targets source-bearing nodes
Context: C4 requires nonempty spans on user-originated checked-core nodes.
When `--verify-core` first ran over the existing golden suite, it exposed
empty spans on compiler-generated application/evidence/type wrapper nodes
created during elaboration and prelude/list desugaring. Those nodes are real
core, but they do not currently preserve a user-origin marker distinct from
their synthetic span.
Decision: Enforce nonempty spans on source-bearing term forms and patterns:
unit, variable, literal, hole, lambda, case, if, binary/unary operator, and
let nodes, plus all patterns. Do not require nonempty spans on compiler-owned
application, constructor, type abstraction/application, evidence
abstraction/application, or annotation wrappers until the frontend records
origin information for generated core.
Consequences: The C4 linter catches empty spans on user syntax without
rejecting already-intentional generated scaffolding. A future resolver/core
origin cleanup can tighten this invariant by marking generated nodes
explicitly instead of relying on node shape.

## #22 — 2026-07-24 — C6 — Default methods use explicit class-body declarations
Context: C6 required class default method bodies, but the plan did not fully
pin the surface syntax or whether defaults should become generic class-table
code or checked instance methods.
Decision: Reserve `default` and parse `default method params = body` entries
inside a class `where` block. Store resolved, span-bearing default bodies on
`ClassMethodDef`; validate each local default against the class method lookup
scheme with the class predicate as a given, then re-check the default at the
instance-specialized method scheme when an instance omits that method. Store
the checked result as an ordinary instance method.
Consequences: Lowering remains unchanged for defaults because filled methods
look like normal checked instance methods. Invalid local defaults are reported
when the class is checked, and omitted methods can share implementation. A
future checked-default representation may be needed if imported defaults need
precise original-file spans for specialization errors or if defaults are meant
to close over non-exported helpers from their defining module.

## #23 — 2026-07-24 — D1 — Builtin identity is shared AST metadata; execution registry stays in VM
Context: D1 asked for `BuiltinId` plus a registry in `solveig-vm`, while the
driver, resolver, checker, and lowerer also need to transport builtin identity
without making frontend crates depend on the VM.
Decision: Define the small `BuiltinId` wrapper and checked-module
`BuiltinDefinition` metadata in `solveig-ast`, alongside the existing compiler
identity wrappers. Keep the executable builtin registry and runners in
`solveig-vm`. The driver owns the D1 term table for `prelude.prim`, injects
that table into the resolver's existing `BuiltinApi`, and uses an empty
virtual `prelude.prim` module for imports/module ordering; builtin definitions
come from the table, not from `.sv` source. `prelude.prim` is explicitly
importable but not added to the implicit prelude set.
Consequences: Frontend and lowering crates can carry builtin identity without
a VM dependency cycle, the VM remains the only place that executes builtins,
and raw primitive operations do not enter ordinary user scope unless imported.
D3 can extend the driver table and VM registry with the real primitive
operation set, then remove D1's temporary probe-only status for `primAddInt`.

## #24 — 2026-07-24 — D2 — String literals and Float equality use explicit compiler bridges
Context: D2 requires `Literal::Str(StrLitId)`, a per-program string constant
pool built in lowering, no semantic dependence on the identifier interner for
user string payloads, monomorphic literal defaults, and a choice for keeping
`Value` `Copy`/`Eq` with `f64`.
Decision: Add a dedicated AST-level string-literal registry that assigns
`StrLitId` values and stores decoded user string payloads separately from
identifier `Symbol`s. Lowering converts the `StrLitId`s it sees into a real
per-program `Vec<String>` constant pool; IR/closure IR/bytecode carry `u32`
string constant indices, and `PushStr` allocates immutable VM heap strings.
Literal typing stays monomorphic for D2: `Int`, `Float`, `Char`, and `String`
directly, with Num-polymorphic literals still deferred. Runtime
`Value::Float(f64)` keeps `Value` `Copy`; `Value` equality and hashing compare
float `to_bits()` values. Language-level Float comparison/equality semantics
remain owned by the D3/D5 builtin/typeclass work.
Consequences: User string literals do not enter identifier semantic paths, and
the VM has an immutable UTF-8 string object backed by a byte arena. The
AST-level literal registry is a bridge until the frontend grows an explicit
parser/module literal-pool artifact; replacing it should not affect bytecode
or VM contracts because those already consume per-program pool indices.

## #25 — 2026-07-24 — D3 — Primitive builtins define total runtime contracts where possible
Context: D3 promotes primitive operations from a temporary `primAddInt` probe
to explicit `prelude.prim` builtins for Int, Float, String, Char, conversions,
and String/[Char] bridges. The plan required documented choices for overflow,
division/modulo by zero, Float behavior, and `floatToInt` truncation.
Decision: Expose named primitive builtins such as `intAdd`, `intDiv`,
`intCompare`, `floatAdd`, `stringCharAt`, `stringCompare`, `stringToChars`,
and `charsToString`; remove the D1 `primAddInt` probe fixture. Int
add/sub/mul/neg use wrapping `i64` semantics, while Int division and modulo
return `RuntimeError` on zero and use wrapping behavior for `i64::MIN / -1`
and `% -1`. Float arithmetic and relational predicates delegate to Rust `f64`,
preserving IEEE-754 NaN/infinity behavior. `floatToInt` truncates toward zero;
NaN/out-of-range values follow Rust's saturating `f64 -> i64` cast. String
length, indexing, slicing, and bridges count Unicode scalar values; `stringSlice`
clamps negative/out-of-range bounds, and `stringCharAt` returns `Nothing` for
negative/out-of-range indices.
Consequences: Primitive operations are explicit importable terms and no longer
special user syntax, except that old `BinOp`/`UnOp` VM instructions remain for
D3 and now share the same Int wrapping/trap behavior until D5 removes their
checker role. String and comparison builtins can return real prelude `Maybe`,
`List`, and `Ordering` values because AST exposes stable helper IDs for those
prelude constructors.

## #26 — 2026-07-24 — D4 — Fixity is a resolver-time syntax rewrite
Context: D4 requires user-defined symbolic operators and imported fixities,
but D5 has not yet moved built-in arithmetic/comparison into typeclass methods.
The parser also still uses dotted names for qualification and `::` for list
patterns/expressions.
Decision: Lex symbolic operators maximally, but map legacy/reserved spellings
back to existing tokens where needed. Parse infix expressions as flat `OpSeq`
syntax and run a syntax-owned Haskell-style fixity rewrite from the resolver,
after local/imported `ModuleApi` fixities are known. Undeclared in-scope
operators default to `infixl 9`; unknown operator use is a resolver error.
Operators starting with `:` are reserved, and `::` stays special list-cons
syntax rather than an ordinary operator. Dot remains a qualification separator
only when written tightly (`a.b`); spaced dot can be declared and used as an
operator. Backtick infix and constructor operators remain out of scope.
Until D5, the old built-in arithmetic/comparison spellings lower through the
existing `BinOp` bridge, while other symbolic operators lower as ordinary
function application.
Consequences: Imported operators carry their fixities with the imported term
API, and D4 can support user-defined operators without changing the checker's
hardcoded numeric/comparison paths yet. D5 can delete the bridge by making
those built-in spellings ordinary prelude class methods. Qualified symbolic
operator references are not special-cased in D4; importing or defining the
operator name is the supported path for infix use.

## #27 — 2026-07-24 — D5 — Operators are ordinary prelude class methods
Context: D5 removes the hardcoded source typing path for arithmetic,
comparison, and unary minus. The D3 primitive builtins still need an efficient
VM-level implementation path, and `prelude.prim` must remain importable without
becoming part of ordinary user scope by default.
Decision: Define the public operator surface in `prelude.typeclasses`:
`Eq` has `(==)` and defaulted `(/=)`, `Ord` has `compare` and defaulted
relational operators, `Num` has `+`, `-`, `*`, and `negate`, and a minimal
`Fractional` has `/` with only the Float instance. Keep Int division and modulo
as ordinary `div`/`mod : Int -> Int -> Int` functions. Keep `eq`, `notEq`,
`less`, `lessEq`, `greater`, and `greaterEq` as compatibility aliases for now,
but require instances to implement the real operator method names. Resolve
operator uses as ordinary term applications after fixity rewriting; `::` stays
reserved list-cons syntax, and unary `-` resolves to `negate`. Remove
`SurfaceBinOp`, source `BinaryOperator`/`UnaryOperator` term nodes, and the
checker's `solve_binary_operator_inference`/`solve_unary_operator_inference`.
Keep `BinOp`/`UnOp` in lower IR/bytecode/VM as internal primitive-instruction
machinery for D3 builtin execution and VM tests, with no source-language
route. Load explicit imports between compiler prelude modules recursively so
`prelude.typeclasses`, `prelude.list`, and `prelude.builtins` can depend on
the virtual `prelude.prim` module while `prelude.prim` remains out of the
implicit user prelude.
Consequences: Source arithmetic and comparison now go through dictionaries,
including Int arithmetic; specialization/inlining for dictionary-free primitive
operators is deferred. `/` is no longer Int division, so Int code must use
`div`; `%` is no longer a language operator, so code must use `mod`.
Hover over dictionary-elaborated operator conditions reports the checked
condition type rather than the old `BinOp` leaf behavior. Decision #21's
source-span mention of binary/unary source nodes is obsolete because those
nodes no longer exist.

## #28 — 2026-07-24 — D6 — IO actions are inert VM values performed by IO main
Context: D6 adds monadic IO while keeping `IO a` abstract and compiler-known.
The phase notes suggested a closure/thunk operational model, required
`pureIO`/`bindIO` plus print/read/args primitives, and required the driver to
perform `main : IO _` without printing the returned value.
Decision: Represent IO as explicit inert heap actions in the VM:
`Pure(value)`, `Bind(action, continuation)`, `Print(text, newline)`,
`ReadLine`, and `GetArgs`. Primitive builtins in `prelude.prim` allocate these
actions but do not perform effects during ordinary expression evaluation. The
VM performs an action only through the IO-main path; `bindIO` performs the left
action, calls the Solveig continuation with the result, then performs the
returned action. The driver detects `main : IO _` from the checked scheme,
executes the IO performer, and returns only captured stdout. Non-IO mains keep
the existing structural display path.
Consequences: IO actions are repeatable values if the same action is performed
again, matching the value-level `IO` model while avoiding unsafe world tokens in
user code. `prelude.prim` remains explicitly importable rather than implicit:
public wrappers for `pureIO`, `bindIO`, `printLine`, `printStr`, and `readLine`
live in `prelude.builtins`; `getArgs`, `seqIO`, `mapIO_`, and the
`Functor`/`Applicative`/`Monad` instances for `IO` live in
`prelude.typeclasses` because they need `List`. Test capture helpers can supply
stdin and program args. The current CLI still runs IO mains with empty supplied
stdin/args and buffered stdout; richer interactive stdio and argv plumbing are
deferred. Do-notation / bind syntax sugar is also deferred after D6.

## #29 — 2026-07-24 — D7 — Value-mode display prefers checked Show evidence
Context: D7 replaces VM-side display heuristics with a principled `Show` class
while preserving fallback evaluation for values whose type has no `Show`
instance.
Decision: Define `class Show a where show : a -> String` in
`prelude.typeclasses`. Provide primitive instances for `Int`, `Float`, `Char`,
`String`, `()`, `Bool`, and `Ordering`, plus structural instances for
`Maybe`, `List`, and `Pair`. Add a public `appendString` wrapper in
`prelude.builtins` so user-written `Show` instances do not need to import
`prelude.prim` just to concatenate display fragments. For non-IO mains, the
driver looks up the Prelude `Show.show` method, synthesizes a hidden
`main.$solveig_show_main = show main` term attached to the entry module,
checks it with the existing evidence solver, lowers it with the program, and
uses the returned heap string as the captured value-mode output. If that
wrapper cannot be checked because no `Show` evidence is solvable, the driver
falls back to structural VM display. IO mains keep the D6 perform path and do
not use `Show`.
Consequences: Pretty value display is now ordinary Solveig code and user types
can opt in by defining `Show` instances. The VM fallback display no longer
recognizes Nat/List/Pair by constructor name or runtime role; it prints
saturated constructors structurally. This deliberately changes any no-Show
user value whose fields previously benefited from list/pair/nat sniffing, and
the `no_show_fallback` golden pins that contract. `Show String`/`Show Char`
escape newline, tab, backslash, and quote characters; broader control-character
escaping and derived `Show` remain future work.

## #30 — 2026-07-24 — PRE-D8 IO practicality — Owner-approved CLI/file IO follow-up
Context: After D7, the owner asked whether IO was practical enough before the
D8 diagnostics/docs sweep, then explicitly approved doing three concrete IO
tasks before D8: harden IO goldens, make CLI IO genuinely interactive with
program args, and add text file IO. The owner also approved moving the old
`example_project` under `examples/` and adding a richer example project.
Decision: Keep the D6 monadic IO model, but extend the performed IO action set
with `ReadFile(path)`, `WriteFile(path, contents, append=false)`, and
`WriteFile(path, contents, append=true)`, exposed publicly as
`readFile : String -> IO String`, `writeFile : String -> String -> IO ()`, and
`appendFile : String -> String -> IO ()`. File IO is whole-file UTF-8 text IO;
relative paths resolve against the Solveig project root, absolute paths are
used as written, and OS/UTF-8/write errors surface as VM runtime errors. The
CLI now performs `main : IO _` with streaming process stdin/stdout and flushes
after every `printStr`/`printLine`; program args are passed after a `--`
separator so compiler flags remain unambiguous. Existing capture APIs continue
to use deterministic supplied stdin/stdout/args for tests.
Consequences: Solveig can now build practical VM-backed terminal programs that
prompt for input, receive command-line arguments, and read/write/append text
files from the project root. This is still not a handle-based or binary IO
API, and do-notation remains deferred. The old demo project is now
`examples/smoke_suite`; `examples/quiz_game` demonstrates file IO, prompts,
printing, generated score files, and a local State monad. A stale VM display
micro-test was updated to match D7's structural fallback display contract.

## #31 — 2026-07-24 — Post-D8 do notation — Future syntax direction
Context: During the D8 docs planning discussion, the owner asked whether
`do` notation would be hard and then chose the desired direction before any
implementation work.
Decision: Future `do` notation should be generic over `Monad`, not IO-only,
and should use indentation-sensitive blocks.
Consequences: D8 documents that `do` notation is not available yet and points
to the agreed future direction. Implementing it remains a separate post-D8
task with parser, layout, desugaring, diagnostics, and golden coverage. The
first version should prefer variable binds and ordinary expression statements;
pattern-bind failure semantics remain a separate design choice.

## #32 — 2026-07-24 — D9 — Owner-approved pre-E generic do notation
Context: Before starting Phase E, the owner explicitly approved implementing
the agreed `do` notation and replacing existing monadic-function usage with
`do` where practical.
Decision: Add `do` as an indentation-sensitive expression form and `<-` as a
do-bind arrow. Keep the feature generic over the existing `Monad` class:
`x <- action` desugars to qualified `prelude.typeclasses.bind`, ordinary
expression statements before the final line desugar through qualified
`prelude.typeclasses.thenM`, and the final statement is the block result. Local
`let name = expr` statements desugar to ordinary `let`. `_ <- action` is
accepted as sequencing and does not bind `_`. The first version only supports
variable binds; pattern binds are deferred until their failure semantics are
designed.
Consequences: `do` notation is now available for `IO`, `Maybe`, `List`, and
user-defined monads with visible `Monad` instances. The desugaring uses
qualified Prelude names so local variables named `bind` or `thenM` do not
change syntax meaning. Existing examples, goldens, docs, and the VS Code
grammar now prefer `do` where it is clearer. Low-level primitive wrappers,
class method implementations, and Applicative implementations that cannot
assume `Monad` remain explicit. Missing monad support is reported through the
existing typeclass diagnostic path, e.g. `Monad Box` as `TC0013`.

## #33 — 2026-07-24 — PRE-E example — Scry mini rule engine
Context: Before Phase E, the owner asked for a complex interactive example
project that demonstrates Solveig features while also serving as a language
stress test. After discussing a mini-Prolog-like S-expression rule language,
the owner approved building it as a split-module example project with its own
language README.
Decision: Add `examples/scry`, named Scry. Scry is a tiny S-expression rule
engine with facts, rules, variables beginning with `?`, conjunction,
disjunction, recursive rules, file-loaded knowledge, and an interactive query
prompt. Keep the rule language deliberately compact: atoms and variables only,
no nested terms, no cut/negation/arithmetic, and no comments in the Scry source
format yet. Split the Solveig implementation into `scry.ast`, `scry.util`,
`scry.parser`, `scry.solver`, `scry.pretty`, and `main`.
Consequences: Scry exercises multi-module Solveig projects, ADTs, String to
`[Char]` parsing, `Maybe` parse failures, list-backed nondeterministic search,
recursive unification/rule solving with freshened rule variables, monadic IO
with `do`, file IO, and interactive stdin/stdout. It is now covered by
`tests/run_project_capture.rs` so the example also acts as a regression test.

## #34 — 2026-07-28 — v2 DIRECTION CHANGE — VM-first, no native backend
Context: After Phase D the owner reviewed the state of the project and asked
for a second architecture review (`SOLVEIG_REVIEW_2.md`). The owner then
changed direction: rather than a Cranelift AOT backend, Solveig should have one
excellent general-purpose concurrent VM, a strong LSP, and strong IO.
Decision: Phase E (ANF, Cranelift, shadow-stack GC, Perceus notes) is
CANCELLED. Phase F (LSP) is SUPERSEDED by the larger Phase H. New phases:
G (foundation repair), H (driver API + LSP), I (VM core restructure),
J (concurrency surface), K (parallelism), L (IO depth). Phase order is
G → H → I → J → K → L, with G a hard gate. See PLAN_OVERVIEW.md v2 for the
full set of locked decisions, which now includes: no native-code backend (12),
GHC-style shared-heap green threads (13), typed channels rather than actor
mailboxes (14), structured concurrency rather than OTP supervision (15),
GHC-style exceptions rather than Result for IO errors (16), staged parallelism
(17), no STM (18), foundation repair before features (19), and CODE_GUIDE.md +
TYPE_REGISTRY.md binding (20). Decision 7 ("no mutable references") is struck:
channels are mutable shared runtime objects, though mutation stays confined to
IO primitives.
Consequences: `solveig-codegen` and `solveig-rt` must not be created.
`solveig-lsp` is added. The VM becomes the primary engineering investment.
Nothing in Phases 0–D is invalidated.

## #35 — 2026-07-28 — v2 — CODE_GUIDE.md and TYPE_REGISTRY.md were missing
Context: The `plan/` folder used for Phases 0–D did not contain CODE_GUIDE.md;
it was written but never delivered into the working set. As a result no Rust
style rules, smart-pointer/lifetime policy, interior-mutability policy, or
duplicate-type rule were in force during Phases 0–D.
Decision: Both files are now part of the plan and binding (locked decision 20).
Phase G retrofits the existing code: G6 unifies duplicated types, G7 splits
oversized files and fixes module hygiene, G8 adopts the clippy configuration
and adds module docs and theory citations.
Consequences: Several review findings (three identical pattern types, the
`utils/` junk-drawer module, `HashMap` everywhere, 14 doc comments in 27k
lines) are attributable to the missing guide rather than to executor error.

## #36 — 2026-07-28 — v2 — Known defects scheduled for Phase G
Context: `SOLVEIG_REVIEW_2.md` identified specific defects. They are recorded
here so they are not rediscovered or silently fixed out of order.
Decision: Each defect is owned by exactly one Phase G task and must not be
touched earlier:
- Global `legacy_*` registries (`OnceLock<Mutex<…>>`) in `solveig-ast` — G1.
- `TyVarId` is a packed/hashed name, so same-named binders in different scopes
  alias, long names can collide, and names over 4 characters display as
  `t2952790016` — G2. Write the failing tests before the fix.
- Driver prints diagnostics and drops its `Session` — G3.
- `Interner` leaks every string via `Box::leak` — G4.
- Lowering panics on holes and unbound names; the VM panics on cyclic
  globals — G5.
- `IRPattern`/`CCPattern`/`BytePattern` are three identical types — G6.
- Six files over 1200 lines; empty `class_elab/` directory;
  `SufraceConstructor` typo; unused `slab`/`petgraph` deps — G7.
Consequences: The `env.rs` quantifier de-duplication in
`class_method_scheme_for_term_lookup` exists to hide the G2 aliasing and must
be deleted as part of G2; if goldens then fail, that is a real bug and the
executor must stop and report rather than reinstating the hack.

## #37 — 2026-07-28 — v2 — IO interpreter recursion and GC rooting (suspected)
Context: `Vm::perform_io` handles `Bind` by recursing into Rust, so native
stack grows per IO step, and it holds `continuation`/`next` in Rust locals
across calls that can allocate while the GC root set covers only the value
stack, `binding_buffer`, globals and two caches.
Decision: Treat this as suspected-but-unverified. Task I1 adds a GC stress
mode and writes the reproducing test *first*; the observed behavior — failure
or no failure — is recorded in DECISIONS.md before I2 changes anything. I2
then replaces the recursion with an explicit IO continuation stack held inside
VM state, which fixes both the stack ceiling and the rooting.
Consequences: If the test does not reproduce a failure, the analysis in
SOLVEIG_REVIEW_2.md §4.1(b) was wrong and the owner must be told; the
trampoline is still required for the stack ceiling and for concurrency.

## #38 — 2026-07-28 — v2 — Concurrency model answers to the owner's questions
Context: The owner asked what links/monitors/supervision are, and how to serve
both CPU-bound and IO-bound workloads.
Decision (recorded so the rationale is not lost): Links (bidirectional death
propagation), monitors (one-way death notification) and supervision trees are
Erlang/OTP concepts tied to the actor model; with typed channels and GHC-style
threads the equivalent is structured concurrency — `withThread`, `race`,
`concurrently`, `timeout` — where a child cannot outlive its scope and a
child's exception propagates to its parent. That is locked decision 15. For
mixed CPU/IO workloads, the GHC design serves both: green threads multiplexed
over N OS-thread capabilities, with blocking IO parked and offloaded. Solveig
stages it: Phases I–J ship one capability (full IO-bound concurrency, no data
races); Phase K adds multiple capabilities for CPU parallelism, behind an owner
checkpoint.
Consequences: Phase I and J must not foreclose Phase K — see PHASE_I
"Forward-compatibility rules".

## #39 — 2026-07-28 — v2 — Open decisions deliberately deferred to their phase
Context: Several design points are genuinely better decided with the code in
front of you than now.
Decision: The following are OPEN and must be decided, documented here, and
tested when their task is reached — the executor decides and records, or asks
the owner if the choice is user-visible and contentious:
- Whether `send` on a closed channel raises or drops (J1; recommended: raises).
- Main-thread exit semantics and uncaught exceptions in spawned threads
  (I5; recommended: GHC's — main exiting ends the program, spawned failures
  are reported and do not).
- Whether pure-code errors (division by zero, incomplete match) are catchable
  by `catch` (J3; recommended: yes, with documented evaluation-order caveat).
- Whether `mask` is required for `bracket` correctness (J4; almost certainly
  yes — do not hand-wave).
- Whether GC closes dropped handles (L1; recommended: no, require `withFile`).
- The default reduction budget (I4) and default capability count (K6), both
  with measurements.
- Whether an event-loop dependency (`mio` or similar) is needed for many
  concurrent sockets (L5) — owner approval required.

## #40 — 2026-07-28 — G1 — Names is explicit AST pipeline state
Context: G1 preferred putting the name registry state on `Session`, with an
allowed fallback if the state needed AST IDs. The registry data is keyed by
`DefId`, `TyConId`, `CtorId`, `ClassId`, `Symbol`, and `StrLitId`.
Decision: `Names` lives in `solveig-ast`, not on `solveig-base::Session`.
Putting it directly on `Session` would make `solveig-base` depend on
`solveig-ast`, inverting the crate graph. Splitting the table across crates
would reintroduce scattered identity state. Instead, the driver creates one
`Names` per compilation, resolver receives `&mut Names`, checker and retained
artifacts clone the table for diagnostics/hover/pretty-printing, and lowering
receives `&Names`.
Consequences: The old process-global registries are gone without changing the
crate dependency direction. The VM receives only runtime-ready data: constructor
roles/tags/names in `CtorRuntimeInfo`, string constants, and the string literal
payload table needed for pattern matching. The packed `TyVarId` helpers were
renamed away from the banned prefix, but their behavior remains deliberately
owned by G2.

## #41 — 2026-07-28 — G2 — TyVarId identity is fresh, not name-derived
Context: G2 found that `TyVarId` encoded short source names and hashed long
ones, so same-named binders aliased and long names could print as fallback
`t...` names. `class_method_scheme_for_term_lookup` also de-duplicated
quantifiers by reconstructed name-derived IDs to hide this aliasing.
Decision: Allocate every source or generated universal type variable through
`Names`, store its display name in the `Names` side table, and let resolver
lexical scopes decide whether a spelling reuses the current binder or shadows
it. `DataDefinition::ty_params`, `RawDataDef::ty_params`, and
`ClassDefinition::params` now store `TyVarId` binders directly. Delete the
class-method quantifier de-duplication hack and concatenate class/method
binders as real identities. Long-name collisions are unreachable by
construction because source text no longer participates in ID construction.
Consequences: Type pretty/hover paths must use table-backed pretty printing
for user-facing names; fallback `tyvar_display_name` is only for contexts that
lack `Names`. Class methods whose method-local `forall` reuses the class
parameter spelling keep distinct binders, and the regression lives in both
source fixtures and a direct checker unit test.

## #42 — 2026-07-28 — G3 — Driver keeps check state and returns diagnostics
Context: G3 required the driver to stop printing diagnostics internally and to
keep the `Session` alive with checked artifacts. The plan sketched
`Compilation::check(&mut self) -> &CheckResult`, but the current driver also
needs to report project-loading/IO/runtime infrastructure failures distinctly
from ordinary parse/resolve/kind/type compilation failures.
Decision: `Compilation` now owns its `Session`, `Names`, retained checked
project, hover artifacts, and latest `CheckResult`. `check` returns
`Result<&CheckResult, DriverError>`: infrastructure failures use typed
`DriverError`, while compilation failures are represented by returned
diagnostics, `success = false`, and a short failure message for CLI
compatibility. Run helpers return `DriverError` and render no diagnostics
themselves. The CLI binary is the diagnostic-rendering boundary, and the
diagnostics golden runner consumes `CheckResult` directly, rendering through
`render_diagnostics_no_color`.
Consequences: `Result<_, String>` is gone from `solveig-driver`, and ariadne
rendering no longer happens outside the CLI/report crates. Phase H's LSP can
reuse returned diagnostics and source maps without re-running through stderr.
The missing-entry diagnostic golden remains a `DriverError` case because no
entry file exists from which structured compiler diagnostics can be produced.

## #43 — 2026-07-28 — G4 — Interner text is Session-owned, not leaked
Context: G4 required removing `Box::leak` from `Interner::intern` while keeping
`Session` retainable for the driver and future LSP. `Session` still uses
interior mutability for the interner, so returning a plain `&str` directly from
`Session::str` would outlive the `RefCell` borrow.
Decision: Store interned text as owned `String`s in the interner and return
`Ref<'_, str>` from `Session::str` via `Ref::map`. Resolver helper paths that
immediately store names now materialize `String`s, avoiding an interner borrow
across mutable resolver/name-table operations. Keep the lookup map owned as
`HashMap<String, Symbol>` rather than introducing a dependency or unsafe
self-referential storage.
Consequences: `Box::leak` is gone and interned text is released when the
`Session` is dropped. Callers that need display text borrow a scoped view;
callers that store names explicitly allocate at that boundary. The owned lookup
map duplicates interned text with the symbol table, which is acceptable for G4
and can be revisited in G8's hot-path map audit if measurements justify it.

## #44 — 2026-07-28 — G5 — Holes stop before lowering; cyclic globals are RuntimeError
Context: G5 required two user-triggerable crash paths to become ordinary
reports: typed holes must not reach lowering, and cyclic top-level thunks must
not panic the VM. The driver already collected typed-hole information during
checking, but there was no golden pinning that the lowering path stays gated.
The VM had bytecode global-name metadata available when it encountered an
already-evaluating thunk.
Decision: Keep holes as a check-time failure: the driver emits `HOLE`
diagnostics, marks the check as failed, and `prepare_project_run` refuses to
lower. `TermExpr::Hole` in lowering is now an `ICE:` invariant if the driver
gate is bypassed. Change `Vm::start_global_eval` to return
`Result<Option<Value>, RuntimeError>` so `GlobalSlot::Evaluating` becomes
`RuntimeError { code: 3, message: "cyclic global `name`" }` and propagates
through `LoadGlobal`, direct global evaluation, and the driver runtime-error
wrapper.
Consequences: Incomplete programs now have a golden structured diagnostic and
cyclic globals report a runtime error naming the cycle target (for example,
`main.left`) instead of crashing the process. Lowering/VM/bytecode production
panic messages were audited and ICE-prefixed where they remain compiler or
bytecode invariants.

## #45 — 2026-07-28 — G6 — Lowered patterns are one shared type
Context: G6 required deleting the parallel `IRPattern`, `CCPattern`, and
`BytePattern` enums, plus the duplicate IR/closure case-arm structs. The plan
suggested `solveig-lower` as the home for the shared representation and left
the concrete spelling open.
Decision: Add `LowerPattern` and `LowerCaseArm<E>` in `solveig-lower::patterns`
and re-export both from `solveig-lower`. `IRExpr::Case` stores
`LowerCaseArm<IRExpr>`, `CCExpr::Case` stores `LowerCaseArm<CCExpr>`, and VM
match tables store `LowerPattern` directly. Keep bytecode `MatchArm` separate
because it owns jump targets and local bind slots rather than an expression
body.
Consequences: Closure lowering no longer recursively translates patterns, and
bytecode lowering no longer converts closure patterns to a bytecode-only enum.
The shared constructor payload uses `Vec<LowerPattern>`, matching the G6 plan's
request to avoid a separate boxed bytecode shape without benchmark evidence.

## #46 — 2026-07-28 — G7 — File splits stay shallow and behavior-preserving
Context: G7 listed several exact split targets and also named `parser.rs` in
the oversized-file context and line-count acceptance. The task also required
deleting `base/src/utils/`, fixing the `SufraceConstructor` typo, deleting the
empty `class_elab/` directory, removing unused dependencies if genuinely
unused, and deleting the `TypeExpr = Ty` alias tracked in TYPE_REGISTRY.md.
Decision: Keep every split as a facade plus shallow child modules, with no
semantic ownership changes. Include the parser split in G7 because it was part
of the phase's oversized-file gate. Keep AST child modules for `names` and
`instances` in addition to the plan's seed list because G1/G6 had already made
those real concepts in `ast.rs`. Keep VM runtime/process design untouched for
Phase I by splitting only call, dispatch, GC, IO, and tests. Move diagnostics
to `solveig_base::diagnostics`, re-export the public diagnostics surface from
`solveig-base`, and remove `base::utils` entirely. Remove `slab` everywhere
because no source uses it; keep `petgraph` only in `solveig-resolve`, where the
module graph uses it. Delete the `TypeExpr` alias and use `Ty` everywhere in
Rust code.
Consequences: Existing external module paths such as
`solveig_resolve::project::*`, `solveig_vm::vm::Machine`, and
`solveig_ast::ast::*` remain stable through facades. `solveig_base::utils::*`
is intentionally gone; consumers should use `solveig_base::{Diagnostic,
TypeError, ...}` or `solveig_base::diagnostics`. G7's clippy pass also removed
a few incidental warnings exposed by all-target clippy, but larger code-guide
work such as module docs, FxHashMap audit, and lint policy remains G8.

## #47 — 2026-07-28 — G8 — Code guide lints, Fx collections, and docs are enforced
Context: G8 required adopting CODE_GUIDE.md in the codebase: workspace clippy
lints, FxHashMap/FxHashSet in compiler hot paths, module docs, public boundary
docs, and theory citations. The codebase still used standard hash maps in many
internal lookup tables, and several large modules had no module-level docs.
Decision: Add the guide lint set under `[workspace.lints.clippy]` and opt in
every package with `[lints] workspace = true`. Add `rustc-hash` as a workspace
dependency through `solveig-base`, re-export `FxHashMap`/`FxHashSet`, and use
those shared aliases in compiler-internal maps/sets. Keep `BTreeMap`/`BTreeSet`
for deterministic/user-visible ordering. Add `//!` headers to standalone
non-trivial modules and crate roots; document the include-fragment based
`type_infer` and `resolver` modules at their parent `mod.rs` files because
inner doc comments inside later `include!` fragments would be invalid Rust.
Use `cargo clippy --workspace --all-targets -- -D warnings` as the clean gate
even though the workspace policy records the individual guide lints as `warn`.
Consequences: Clippy is now clean across all targets under the G8 lint set, and
future guide violations surface during the normal all-target clippy pass. The
Fx collection vocabulary is centralized in `solveig-base`; crates that need it
depend directly on `solveig-base` rather than naming `rustc-hash` themselves.
The broad warning cleanup tightened a few internal helper signatures from owned
values to borrowed inputs, but the public compiler behavior and output remain
covered by the existing golden and workspace tests.

## #48 — 2026-07-28 — G9 — Prelude cache is per-Compilation only
Context: G9 required caching the 562-line compiler Prelude inside
`Compilation`, measuring both full `cargo test` wall time and a single-file
check before/after, and avoiding global mutable state, cross-process cache
files, or serialization.
Decision: Add `PreludeCache` to `Compilation`. It stores compiler-owned Prelude
`ModuleFile`s, the post-Prelude `Names` state, seeded builtin/module APIs,
typed APIs, checked modules, module files, instance-id state, and the cached
Prelude `ModuleId` map. Reuse is allowed only when the current `ModuleTable`
assigns the same IDs to the cached compiler Prelude modules, and a
`verify_core=true` check only reuses a cache that was built with core
verification. The cache predicate is restricted to the driver-owned virtual
Prelude modules (`prelude.builtins`, `prelude.list`, `prelude.typeclasses`,
`prelude.prim`) so a user source module under `src/prelude/` cannot be retained
stale.
Measurements: before `cargo test --workspace` real 24.91s; after warm
`cargo test --workspace` real 24.59s. Before 50 repeated checks of
`tests/golden/run/smoke_arith` on one `Compilation`: 7714ms; after: 783ms
(about 90% faster). The full suite is essentially flat because most tests
construct fresh `Compilation`s and G9 intentionally rejected global or
cross-process caching.
Consequences: Repeated checks on one retained driver instance avoid reparsing
and rechecking compiler Prelude while preserving fresh user-module checking.
The source map no longer gains duplicate `<compiler-prelude>` files on the
cached path. Future H-phase overlay/incremental work can build on this retained
driver state without introducing process-global compiler state.

## #49 — 2026-07-28 — v3 — Phase H redefined around a lossless CST
Context: Phase H (v2) was a 10-task LSP phase built on the existing AST. Two
things changed it. First, the owner wants good formatting and rejected
tree-sitter. Second, the reviewer's earlier claim that a CST would require
rewriting the parser was wrong: rust-analyzer's parser is also hand-written
recursive descent, and the change is to its *output path* (emit
StartNode/Token/FinishNode/Error events, let a builder assemble the tree), not
to its parsing or recovery logic.
Decision: The parser produces a lossless CST (locked decision 21). It is
hand-rolled, not `rowan` — green/red trees exist to make incremental reparsing
cheap on very large codebases, which Solveig does not have. Node kinds are
hand-written, not generated by `ungrammar`. The surface AST stays **owned** and
is lowered from the CST, because fixity resolution reshapes `OpSeq` into a tree
the CST does not contain, so a typed-view AST (rust-analyzer's model) cannot
represent it. Every AST node carries a `CstId`. Phase H is redefined as two
parts, H1–H8 (syntax foundation) and H9–H24 (LSP and editor integration), with
invariant I11 — byte-for-byte text reconstruction over every `.sv` in the
repository — as the gate between them.
Consequences: The old H1–H10 numbering is replaced; this is a one-time
authorized restructure, permitted because no H task had started. Formatting
(H24) becomes much safer: round-trip verification is a string equality check
rather than a semantic AST comparison. Tree-sitter is rejected (decision 29)
with revisit conditions recorded in EDITOR_SUPPORT.md §4. Type aliases, doc
comments, operator sections and backticks-with-fixity are added in Part 1
because they touch the lexer and CST node set and are cheapest to do while
that code is already open.

## #50 — 2026-07-28 — v3 — Phase K cancelled; concurrency only
Context: v2 locked GHC-style shared-heap parallelism (decision 13) when the
goal was "a really good VM". The owner's goals since sharpened to "a practical
general-purpose language soon, with as little hairiness as possible", and the
first real programs are a concurrent downloader, a scraper, and a Lisp
interpreter. None needs parallelism; the downloader and a web service need
concurrency only.
Decision: Decisions 13 and 17 are struck; decision 25 replaces them.
Concurrency only — green threads on one OS thread with blocking IO offloaded.
Phase K is cancelled. Parallelism becomes a documented open question in
PARALLELISM_NOTE.md, which records why it was deferred, the three rules that
keep it addable (no VM state in statics; `Value`/`ObjId` meaningful only
alongside their own heap; `Runtime` owns everything shared), and four design
options with their trade-offs (isolated runtimes, a narrow `parallelMap`,
BEAM-style per-thread heaps, shared heap).
Consequences: The most expensive and most dangerous phase in the plan is gone —
no concurrent allocation, no stop-the-world rendezvous, no atomic blackholing,
no work stealing. Because Solveig's data is immutable, sharing versus copying
is unobservable, so no program written now becomes wrong under any later
choice. Deferring does implicitly favour isolated-style parallelism later;
shared-heap would be a heap and GC redesign. That trade is accepted knowingly.

## #51 — 2026-07-28 — v3 — One continuation stack; no interpreter re-entry
Context: The VM keeps state on two stacks — its own, and the Rust native stack
it re-enters through `call_value_for_result` and (before Phase M) a recursive
`perform_io`. Every current and future problem traces to state living where the
VM cannot see or suspend it: the IO stack ceiling, the unrooted-value GC
hazard, green threads, exceptions, cancellation, REPL interruption, and
debugger stepping.
Decision: Locked decision 22. One explicit continuation stack inside the VM;
the interpreter never recurses into itself from Rust. Every suspension point is
the same operation — push a frame, return to the loop. Phase M removes the
unbounded IO recursion; Phase I (task I1) removes the remaining bounded
re-entry. Delimited continuations are a runtime capability, never a surface
feature (decision 28 forbids user-facing effect handlers).
Consequences: Green threads, exceptions (Phase P), interruption and `timeout`
(Phase J), and Ctrl-C in the REPL (Phase N) are one mechanism with four entry
points rather than four features. A copying collector becomes possible, because
values on a Rust stack cannot be moved but values in an explicit continuation
stack can. Debugger stepping stays cheap to add later (task I8).

## #52 — 2026-07-28 — v3 — Generational GC designed in from the start of Phase I
Context: The current collector is mark-sweep over `Vec<Option<HeapObject>>`
with a free list: collection cost is proportional to heap size, allocation
walks a free list, and nothing compacts. Functional programs allocate heavily
and almost everything dies immediately.
Decision (owner): build the generational collector as part of Phase I rather
than retrofitting it. Bump-allocated nursery, copying minor collections, the
existing mark-sweep retained for the old generation initially. Object layout
and forwarding are designed *before* implementation (task I3) and written into
`docs/vm.md`. The allocation-limit check doubles as the safe point, following
GHC.
Consequences: Immutability means write barriers are needed only where an old
object can come to reference a young one — global thunk forcing and channel
state — which is a short, enumerable list. That list is a correctness artifact
in `docs/vm.md` and every task adding mutation must update it. `ObjId` remains
an index (CODE_GUIDE §4 forbids data in ID bits) and the collector rewrites
roots and traced fields; ids are stable only within a collection cycle, which
must be documented. Precise, complete rooting stops being merely good hygiene
and becomes mandatory: unrooted values are stale pointers after objects move,
not merely leaks.

## #53 — 2026-07-28 — v3 — Bifunctor IO replaces the exception model
Context: Decision 16 (v2) specified GHC-style exceptions with a closed
`IOError`. The owner asked whether try/catch is dated; the modern consensus for
*expected* failures is errors-as-values visible in the signature (Rust, Zig,
Swift 6 typed throws, Gleam, Roc). `instance Functor (Pair e)` already exists in
the prelude, proving partial application of two-parameter constructors in
instance heads works, so `Monad (IO e)` is available.
Decision: Decision 24. `IO e a`, keeping the name `IO`; `type Task a = IO
IOError a` in the prelude (which is why type aliases, decision 27, are needed
first). Three channels kept distinct: typed errors (in the signature, handled
by `catchError`/`mapError`, no unwinding); defects (division by zero, explicit
`error`, exhaustion — unwind to a scope boundary); interruption (`killThread`,
`timeout`, `race` losers — delivered at safe points, `bracket` still releases).
Built-in primitives use a closed `IOError`; user code maps into its own error
types explicitly, accepting `mapError` at the seams rather than adopting row
types.
Consequences: A correction to the earlier analysis — **incomplete matches are
not runtime faults**. TC0016 catches them at compile time, so the VM's `Trap`
is a should-be-unreachable fallback and the defect channel is genuinely small.
The exception machinery shrinks to defects plus interruption, which is a net
simplification of the old Phase J3. Phase P is a breaking change: every IO
signature in the prelude, examples, docs and goldens migrates in one phase.

## #54 — 2026-07-28 — v3 — Ordering, new phases, and surface-area discipline
Context: The owner wants editor support first, then the VM, and a practical
language as soon as possible; and explicitly does not want the language to
accumulate C++/Haskell-style redundancy.
Decision: Phase order is G ✅ → M → H → I → N → P → J → L → O. Phase M
(runtime safety fix) is inserted before H because it fixes a live bug — the
native stack ceiling any IO loop hits, and the suspected GC rooting hazard —
and is only two or three sessions. New phases: N (REPL, interruptible), P
(bifunctor IO), O (performance, after the language is feature-complete).
Decision 28 adds surface-area discipline with a closed "no" list (no laziness,
records with field punning, newtype/data distinction, GADTs, type families,
MPTCs, async/await, STM, OTP supervision, user-facing effect handlers, or
macros) that the executor may not add to; changing it is an owner decision.
Decision 30 makes acceptance programs drive scope: a phase claiming a
capability is not done until a real program using it is in `examples/` and
golden-tested. Phase J's is a concurrent downloader-and-processor.
Consequences: Three redundancies flagged for removal or exclusion — `MVar` and
semaphores are excluded from Phase J (channels already solve those problems),
the non-`Show` display fallback is removed in Phase N once `Show` coverage is
good, and backticks were kept at the owner's request while noting they are the
one syntax addition to drop if regretted. Phase J6's TLS question (almost every
downloadable URL is HTTPS, and TLS means a real dependency) must be decided and
recorded before J6 starts; the recommendation is a locally spawned plain-HTTP
test server so the golden stays hermetic.

## #55 — 2026-07-28 — v3 — Phase G review findings (leftovers scheduled as M1)
Context: An independent review verified Phase G's exit criteria mechanically
rather than from the session log: zero `OnceLock`/`static mut`/`legacy_`, zero
`Box::leak`, zero non-ICE panics outside tests (a naive grep suggests 25, but
`panic!(` and the `ICE:` text sit on different lines — a context-aware audit
gives 0), 340 Fx collection uses with zero `std::collections::HashMap`, no
`Result<_, String>` in the driver, clippy policy in place. The G2 aliasing fix
is real: the de-duplication hack was deleted and the goldens held, with the
shadowing case added as both a fixture and a checker unit test.
Decision: Four leftovers are scheduled as task M1 rather than reopening Phase
G: three files remain over the ~700-line target with no test module accounting
for it (`bytecode.rs` 927, `constraints.rs` 873, `compile/pipeline.rs` 852 —
`core_lint.rs` 1049 is fine, its tests start at 824); one `Result<Kind, String>`
survives in `inference_ctx.rs:224`; the pre-A6 root crate's `src/main.rs` is
still tracked in git; and stray empty `compile/` and `resolve/` directories
exist in the tree.
Consequences: Phase G stays closed. The work was of good quality and the
DECISIONS entries #41–#48 are honest, including G9's measurement showing the
full test suite stayed flat while repeated single-file checks improved ~90%.

## #56 — 2026-07-28 — v3 correction — `src/main.rs` is the CLI, not a leftover
Context: The v3 draft of task M1 instructed the executor to delete the tracked
`src/main.rs` at the repository root, describing it as a remnant of the pre-A6
root crate. The owner questioned whether that would break `cargo run`. It would
have.
Decision: `src/main.rs` stays. The root `Cargo.toml` *is* the `solveig` package
(`name = "solveig"`, depends on `solveig-driver` and `solveig-report`, uses
`clap`), its binary is `src/main.rs` — 48 lines of argument parsing plus a call
into `Compilation` — and it also serves as the workspace root. There is no
`crates/solveig` directory; the CLI simply lives at the top level. The layout
diagram in PLAN_OVERVIEW.md is corrected to say so, and M1 now explicitly
forbids deleting or relocating it.
Consequences: The plan's actual requirement — a thin CLI over the driver, and
the CLI as the only place diagnostics are rendered — is already satisfied by
the current arrangement. Moving the package into `crates/solveig` would mean
moving the workspace root: pure churn with real risk and no benefit. M1's
acceptance criteria now include that `cargo run` still works. This entry exists
because a plan instruction to delete working code is the most dangerous kind of
plan error, and the review process that caught it was the owner reading the
task, not the executor running it.

## #57 — 2026-07-28 — M1 — Phase G leftovers are behavior-preserving cleanup
Context: M1 clears the remaining Phase G exit-audit leftovers before the
runtime safety work starts. The owner explicitly corrected the old
`src/main.rs` deletion instruction; see #56.
Decision: Treat M1 as mechanical cleanup only. Split `bytecode.rs`,
`constraints.rs`, and driver `compile/pipeline.rs` into smaller same-module
fragments without changing exported behavior; reuse the existing typed
`KindError` for `Context::kind_of_type`; remove only empty untracked
`compile/` and `resolve/` directories; keep root `src/main.rs` unchanged.
Consequences: Phase G remains closed while the M hard gate can proceed to the
actual runtime-safety work. The root CLI remains the supported `cargo run`
entry point, and M1's verification includes a direct
`cargo run -- --project-root examples/smoke_suite` check.

## #58 — 2026-07-28 — M2 — IO/GC stress reproducer fails before runtime changes
Context: M2 requires writing and running the long IO-bind reproducer before
changing the runtime, then recording what actually happens. The reproducer is
an ignored integration test that runs the root `solveig` CLI on a temporary
project with 200,000 recursive IO binds; each step reads a line, appends an
empty string, and prints the result. It passes `SOLVEIG_GC_STRESS=1`, although
before M2 implementation that environment variable is not wired up yet.
Decision/observation: Before any VM GC/stress/rooting changes in M2, running
`cargo test --test run_project_capture io_bind_chain_allocates_under_gc_stress
-- --ignored --nocapture` fails. The child process aborts with signal 6 after
printing 1,342 bytes; stderr says `thread 'main' has overflowed its stack` and
`fatal runtime error: stack overflow, aborting`. The parent test sees a broken
pipe while writing the 200,000-line stdin because the child has already
aborted.
Consequences: SOLVEIG_REVIEW_2.md §4.1(a) is confirmed. This run does not by
itself confirm or disprove §4.1(b)'s latent GC-rooting hazard, because the
native stack ceiling is hit first and the stress environment knob was not yet
implemented. M3 remains required for constant native stack and to make this
ignored reproducer pass; M2 still adds stress mode and a central `Roots`
enumeration so M3 can add `current` and `io_stack` to it.

## #59 — 2026-07-28 — M2 — Stress mode uses central Roots and temporary IO roots
Context: After wiring `SOLVEIG_GC_STRESS=1`, an early stress run reached the
small `io_do` golden and failed with `dangling heap ref 18`, confirming the
rooting hazard from SOLVEIG_REVIEW_2.md §4.1(b) once collection was forced at
IO allocation boundaries.
Decision: Add `Roots` in `vm/gc.rs` as the single root enumeration used by the
collector and by a debug-only post-sweep walk. Its current roots are the VM
value stack, pattern binding buffer, short-lived temporary roots, evaluated
globals, nullary-constructor cache, and Bool cache. Add a `temporary_roots`
buffer to `Vm` for values removed from the stack but still live across a safe
point, including heap callees during application and the current recursive IO
action/continuation/next action while M3 is still pending.
Consequences: The scoped stress gate,
`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm --lib`, now passes, and the
normal golden suite remains byte-identical. The 200,000-bind IO reproducer
still aborts with native stack overflow, now cleanly isolating the remaining
M3 problem: replace recursive `perform_io` with the explicit `current` plus
`io_stack` machine, then unignore/pass that reproducer.

## #60 — 2026-07-28 — M3 — IO execution is an explicit VM-rooted machine
Context: M3 removes the native recursion identified in SOLVEIG_REVIEW_2.md
§4.1. The owner authorized proceeding through the v3 runtime-safety gate, and
the M3 acceptance criteria require both the M2 stress reproducer to pass and a
one-million-step IO loop to run in constant native stack.
Decision: Store the IO machine inside `Vm` as `io_current: Option<Value>` and
`io_stack: Vec<IoFrame>`. `Roots` now marks the current action and every
`IoFrame::Bind` continuation. The IO loop performs primitives directly and
treats their result as `Pure`; applying a bind continuation still re-enters the
bytecode interpreter through `call_value_for_result`, but only for one bounded
result before returning to the loop. Keep `temporary_roots` for heap callees
and `getArgs` construction, not for IO control flow. The active M2 stress
regression is unignored but tuned from 200,000 to 10,000 steps after the 200,000
version was still running after 150 seconds under collect-on-every-allocation;
the old pre-M3 failure happened after 1,342 bytes of output, so 10,000 steps
still exercises the former stack ceiling while keeping `cargo test --workspace`
practical. A separate golden fixture and integration test run 1,000,000 IO
binds on a 2 MiB native stack.
Consequences: Long IO loops no longer consume one Rust stack frame per bind,
and IO control state is visible to the GC. Existing IO goldens stay
byte-identical; the only golden-output addition is the new M3 regression case.
Phase I still has real work: remove the remaining bounded interpreter re-entry
when the VM grows one continuation discipline for all execution.

## #61 — 2026-07-28 — H1 — Lexer is lossless while the old parser filters trivia
Context: H1 begins Phase H's lossless CST foundation. The current parser still
constructs the owned surface AST directly, so feeding it trivia tokens would be
a behavior change before H2's event stream exists.
Decision: `lexer::lex` now returns the full lossless token stream: significant
tokens, trivia tokens for whitespace/newline runs/line comments/nested block
comments, zero-width synthetic layout tokens, and EOF. `PosToken` carries the
synthetic flag and provides `source_text`, which returns empty text for virtual
layout tokens. Layout insertion keeps trivia in the output stream but bases
indentation decisions on significant tokens only. Until H2, `parse_source`
passes the lexer output through `lexer::parser_tokens`, preserving the old
parser's significant-token view.
Consequences: H1 satisfies the mechanical round-trip gate for tokens without
forcing the parser/CST migration early. H2 can consume the same full token
stream when it starts emitting `StartNode`/`Token`/`FinishNode`/`Error` events.
Existing parse diagnostics and program output stay byte-identical.

## #62 — 2026-07-28 — H2 — Parser events bridge to the old AST until H4 lowering
Context: H2 asks the parser to emit a flat event stream, while H3 owns the
concrete `SyntaxNode` type and H4 owns CST-to-AST lowering with `CstId`s. The
current driver, resolver, checker and golden suites still require
`ParsedModule.defs` to exist before H3/H4 are implemented.
Decision: H2 emits the real `Event` stream now and stores it on `ParsedModule`
beside the full H1 token stream, but keeps the existing owned surface AST
construction path alive until H4 replaces it with CST-to-AST lowering. The
parser consumes the full lossless token stream, skips trivia only for parsing
decisions, emits every token index exactly once, and uses checkpoint/restore
to roll back speculative parser events with speculative token position. Error
recovery remains behavior-preserving for diagnostics and old AST output, while
the event stream records recovery as `SyntaxKind::Error` nodes containing the
parse diagnostic event and the recovered token text.
Consequences: H2 is reviewable and behavior-preserving without inventing the
H3 CST early or touching downstream phases before H4. The temporary duplicate
output is constrained to `ParsedModule` and is removed by H4, when the AST is
lowered from the CST and every AST node gains a `CstId`. H3 can now build and
round-trip a hand-rolled CST from the stored tokens and events.

## #63 — 2026-07-28 — H3 — CST is an owned arena with token ids
Context: H3 requires a hand-rolled CST with parent navigation and lossless text
reconstruction, while decision 21 rejects `rowan` and `Weak` parent links. The
shape in the phase file names `SyntaxNode` and `NodeOrToken`, but the concrete
API still needed an id strategy that H4 can carry into the owned AST.
Decision: `SyntaxTree` owns the token stream and an arena of `SyntaxNode`s.
Nodes are addressed by `CstId`; tokens are addressed by `TokenId`; ordered
children are `NodeOrToken::Node(CstId)` or `NodeOrToken::Token(TokenId)`.
Parent navigation is stored as node parent ids plus a token-parent table.
Parse diagnostics from `Event::Error` attach to the currently open syntax node
so recovered `SyntaxKind::Error` nodes retain diagnostic structure. Source
reconstruction walks the tree children and emits each token's source text,
with synthetic layout tokens contributing empty text.
Consequences: The CST has no lifetimes, `Rc`, `Arc`, `Weak`, or global state,
and H4 can put `CstId`s on AST nodes without inventing a second reference
scheme. During the H3-to-H4 bridge, `ParsedModule` retains the CST alongside
the H2 token/event fields and existing surface AST; H4 removes that temporary
duplication when AST lowering starts from the CST.

## #64 — 2026-07-28 — H4 — Owned AST is lowered by replaying the parser over the CST token stream
Context: H4 removes the temporary H2/H3 duplicate parser output while keeping
the surface AST owned. Writing a second CST-walking grammar for the AST would
create the exact parallel syntax implementation that Phase H is trying to
avoid, but the CST still needs to be the public parse artifact that anchors
editor features.
Decision: `ParsedModule` now exposes the `SyntaxTree` plus owned imports and
surface definitions; it no longer stores the H2 token/event vectors. Public
parsing first emits events and builds the CST, then lowers the owned AST by
replaying the existing recursive-descent semantic actions over `SyntaxTree`
tokens with event emission and diagnostic reporting disabled. A CST preorder
cursor assigns source `CstId`s to AST nodes. Speculative parser branches that
were checkpoint-rolled-back in the event pass are absent from the CST; during
replay those transient nodes borrow the enclosing CST id and do not consume
the preorder cursor, and their values are discarded by the same restore path.
`Spanned<T>` is now `(T, Span, CstId)`, while unwrapped surface structs carry a
named `cst_id` field. Fixity resolution and do-notation desugaring preserve
metadata by inheriting the nearest source CST id for synthetic AST nodes.
Consequences: There is still one grammar implementation, one CST type, and one
owned surface AST type family. Downstream resolver/checker/lowering/VM behavior
stays byte-identical, but later LSP work can walk from retained surface AST
nodes back into the lossless CST.

## #65 — 2026-07-28 — H6 — Type aliases expand in the resolver, with alias-specific provenance only
Context: H6 adds Haskell-style type aliases and requires the checker never to
see aliases. The owner approved doing this step before H7, and Phase P needs
aliases later for the IO/error model. The open design point in H6 was how far
diagnostics should preserve alias names after expansion.
Decision: `type Name a b = Ty` is a top-level declaration. Alias names share
the type-constructor namespace for duplicate/import ambiguity purposes, but
module APIs store them separately from data type constructors so the resolver
can decide whether to expand or construct. The resolver resolves local aliases
before other declarations, expands aliases wherever `SurfaceTy` appears, and
exports resolved `TypeAlias` bodies through typed module APIs for importers.
Aliases must be applied to exactly their declared parameter count; fewer
arguments produce a partial-application diagnostic, more arguments produce an
arity diagnostic, and recursive expansion reports a cyclic-alias diagnostic at
the alias use that closes the cycle.
Consequences: Core `Ty`, the kind checker, the type checker, lowering, and the
VM remain alias-free. Alias-specific diagnostics mention the alias name for
full-application and cycle errors. Ordinary kind/type errors after successful
expansion use the expanded core type and do not retain an alias-origin stack
yet; richer alias provenance can be added later for LSP hover or diagnostics
if it proves valuable.

## #66 — 2026-07-28 — H7 — Doc comments attach from CST trivia into DefId-keyed APIs
Context: H7 needs Haskell-style `-- |` and `-- ^` comments for future hover and
completion, while Phase H still keeps comments as lossless CST trivia rather
than making them significant syntax.
Decision: `-- |` line-comment blocks attach to the next declaration,
constructor, or class method when no blank line separates the doc block from
that item; multiple adjacent `-- |` lines are joined with newlines. `-- ^`
attaches only when it appears on the same line as the item's last significant
token. If both forms attach to the same item, their text is concatenated with a
newline. The owned surface AST stores text-only `DocComment` values; source
positions remain available through CST trivia and the attached AST `CstId`.
Module APIs and typed module APIs expose docs as `DefId`-keyed maps and copy
them through filtered imports, including class-selected method imports.
Consequences: The parser still has one lossless trivia model and one owned AST
lowering path. Hover/completion can look up imported docs by the same `DefId`
identity used for schemes, constructors, classes, and aliases. Richer markdown
structure, doc spans, and generated prelude/builtin docs remain future editor
work rather than part of H7.

## #67 — 2026-07-28 — H8 — Backticks reuse term fixity; sections lower to lambdas
Context: H8 finishes the Phase H syntax-foundation work with operator
sections and backticked infix names while preserving D4/D5's resolver-time
fixity architecture.
Decision: Backticked lower-case value names parse as `BacktickOperator` and
are stored as the same `Symbol` operator payload used by symbolic operators,
so ``x `f` y`` and ``infixl 4 `f``` go through the existing term namespace,
import, and fixity maps. Operator sections are explicit `SurfaceExpr` variants
and lower in the resolver to one-argument lambdas with an internal `$section`
binder; the operator is validated with `resolve_operator_fixity` before
lowering. `(- e)` remains prefix unary negation, not a section, following
Haskell 2010; `(subtract e)` is the section-friendly spelling and `subtract`
is now in the Prelude. Backticked constructor patterns are accepted only as a
binary prefix-constructor pattern spelling, without adding constructor-operator
fixity or a constructor operator namespace.
Consequences: There is still one infix/fixity implementation and one surface
expression type family. Formatter/LSP can identify sections and backtick
syntax from CST node kinds. Constructor operators remain reserved; if they are
ever added, they need an owner decision and a real constructor fixity
namespace.

## #68 — 2026-07-28 — H9 — Source overlays are compilation-owned and shadow disk
Context: H9 begins the LSP-facing half of Phase H. Editor buffers need to feed
the existing driver pipeline before the language server crate exists, and
unsaved files must participate in the same module discovery as disk files.
Decision: The driver now has one concrete `SourceProvider`, owned by
`Compilation`. It stores overlay text by a lexical path key, reads an overlay
before disk, and reports a path as available if either an overlay or a disk
file exists. `Compilation::set_overlay` and `Compilation::clear_overlay`
accept project-relative or absolute paths and clear retained checked artifacts,
but they do not discard the compiler Prelude cache; the existing Prelude cache
id check still decides whether reuse is valid. This remains a concrete type,
not a trait, because the current abstraction boundary has one real stateful
implementation and no need for dynamic dispatch.
Consequences: H12 can wire `didOpen`/`didChange`/`didClose` directly into
`Compilation` without building a second project loader. Import paths are still
derived from module names in one place, while the provider decides whether the
path is backed by editor text or disk. Later single-file and incremental work
can build on the same source boundary instead of adding parallel LSP-only
source maps.

## #69 — 2026-07-28 — H10 — SourceMap owns negotiated position conversion
Context: H10 prepares diagnostics and editor features for LSP 3.17 position
encoding negotiation. The official spec defines positions as zero-based
line/character pairs, with the `character` unit determined by the negotiated
`PositionEncodingKind`; UTF-16 is mandatory/default and UTF-8 counts bytes.
Decision: `solveig-base` now owns `SourcePosition` and `PositionEncoding`, and
`SourceMap` is the only place that converts between byte offsets and
line/character positions. The compiler crates do not depend on `lsp-types`;
that crate remains an H12 protocol-boundary dependency. `PositionEncoding`
supports `Utf8` and `Utf16` only, matching the phase scope and the editors
Solveig intends to support first. UTF-16 is the Rust `Default` because LSP
requires it as the fallback. CRLF separator interiors collapse to the end of
the preceding line, and oversized line/character inputs clamp to the nearest
valid file position.
Consequences: Diagnostics, hover, definition, semantic tokens, text edits, and
later formatting can share one conversion path once the LSP crate exists.
Byte spans remain the compiler's internal source truth; `SourcePosition` is an
editor boundary type, not a replacement for `Span`/`FileSpan`. UTF-32 remains
out of scope unless an owner-approved editor need appears later.

## #70 — 2026-07-28 — H11 — User-module rechecks reuse retained checked artifacts by source hash
Context: H11 needs editor-speed checks before the LSP crate exists. G9 already
removed the compiler Prelude from the steady-state cost, but every overlay edit
still rebuilt all user modules. The checker can already skip modules present in
the frontend `checked`/`typed_apis` maps, so the safest path is to feed that
existing mechanism rather than add a parallel incremental framework.
Decision: The driver keeps a concrete per-`Compilation` `IncrementalCache` for
user modules only. Each loaded `ModuleFile` carries an in-process source hash;
after a check, the cache retains source hashes, module ids, `Names`, module
APIs, typed APIs, checked modules, module-file ids, the next instance id, and
the `verify_core` mode. On the next check, reuse is allowed only when
`verify_core` remains compatible, the current module id and source hash match,
and all checked/API artifacts are present. Changed modules are expanded through
the current reverse import graph, so dependents recheck while dependencies and
unrelated modules are reused. The cache is owned by `Compilation`, survives
overlay edits, and is not global or cross-process. `CheckResult` exposes the
freshly checked and reused module names for tests and later LSP scheduling
observability.
Consequences: H12 can keep one `Compilation` per workspace and rely on full
source-sync checks without rechecking clean modules. This is deliberately not
Salsa-style fine-grained incrementality: a changed module is fully resolved
and typechecked, and parse/project-load failures before frontend construction
still report through the existing diagnostic path. Single-file editor opens use
`Compilation::for_source_file`; it walks upward for `src/main.sv` and falls
back to the opened file's parent directory as a one-module project when no
marker exists.

## #71 — 2026-07-29 — H12 — Diagnostics LSP is stdio-only, honest, and compilation-backed
Context: H12 introduces the first long-running editor process. The existing
driver state is single-threaded, but `tower-lsp` backends are held inside async
tasks and need `Send + Sync` state. The plan also requires no custom protocol,
no duplicate diagnostics model, cancellation of stale checks, and diagnostic
clears for files that become clean.
Decision: Add a dedicated `solveig-lsp` crate using `tower-lsp`, `lsp-types`,
and `tokio`, and expose it from the root CLI as `solveig lsp` over stdio. The
server advertises only the H12 surface: negotiated `positionEncoding` and full
text-document sync. Hover, definition, completion, semantic tokens, code
actions, and formatter capabilities remain unadvertised until their owning
tasks. Server state is one async-locked `ServerState` per backend, with one
`Compilation` per workspace root or single-file root. `didOpen`/`didChange`/
`didSave`/`didClose` and watched-file changes feed the existing H9 overlay and
source-provider boundary. Checks are debounced at 150ms; superseded pending
checks are aborted; a monotonic revision guard prevents stale publications;
and compilation/check panics are caught so one bad check does not kill the
session. The LSP diagnostic payload is generated only at the protocol boundary
from `solveig_base::Diagnostic` plus `SourceMap` positions. Immutable shared
module API handles (`SharedModuleApi`, `SharedTypedModuleApi`, and the builtin
API handle used by the driver) were changed from `Rc` to `Arc` so this state is
safe to hold in the async LSP backend.
Consequences: H13+ editor features build on this crate and should extend the
same `LspServer`/`ServerState` instead of introducing a second server path.
The VS Code extension is still regex-based until H20 and will need to launch
`solveig lsp`. Diagnostic tests now cover every `tests/golden/diag` fixture by
code and LSP range, plus lifecycle clearing and a paused-clock in-process
server harness. `scripts/lsp_smoke.py` is a manual stdio smoke client for the
README instructions, not a second protocol implementation.

## #72 — 2026-07-29 — H13 — Hover semantics stay in the driver, LSP only formats
Context: H13 needs hover for typed expressions, definitions, constructors,
class methods, module imports, Markdown rendering, and doc comments. The plan
requires editor features to come from compiler artifacts rather than parallel
text scanners, but declaration names and import module names were not all
retained in the H12 artifact snapshot.
Decision: Add `solveig_driver::HoverInfo` as the semantic hover payload and
retain resolver reference spans, declaration-name spans, explicit import spans,
module display names, module paths, docs, and identity tables in
`CompilationArtifacts`. `Compilation::hover()` remains the compatibility API
returning only the rendered signature, while `hover_info()` and
`hover_at_position()` expose the richer payload. The LSP crate advertises
`textDocument/hover` and converts `HoverInfo` to fenced Solveig Markdown plus
optional doc text at the protocol boundary. Hover requests run a normal
checked driver pass against the current overlays and are panic-contained at the
workspace request boundary.
Consequences: H14 definition/references/symbols can reuse the same retained
resolution and declaration span data rather than introducing another index.
Hover currently reports local binders through typed expression spans; precise
hover over desugared synthetic binder references inside `do` blocks remains a
future CST/source-mapping refinement rather than an H13 blocker.

## #73 — 2026-07-29 — H14 — Navigation semantics stay in the driver and survive reused checks
Context: H14 adds go-to-definition, references, document symbols, and
workspace symbols. The plan requires these editor features to use compiler
artifacts, not a parallel text scanner. H11's incremental cache can reuse
unchanged modules on repeated LSP requests, so the H13 resolver side tables
must remain available when a module is reused.
Decision: Add driver-owned `SourceSymbolKind` and `SourceSymbol` DTOs for
declaration symbol trees, and expose definition/references as `FileSpan`
queries from `Compilation`. The LSP crate only converts driver payloads into
`lsp_types::Location`, `DocumentSymbol`, and `SymbolInformation` at the
protocol boundary. Extend the per-`Compilation` `IncrementalCache` and
`PreludeCache` with resolver resolution side tables; when a user module is
reused after a fresh parse, cached resolution spans are rebased onto the
current module `FileId`. Source path lookup prefers the newest retained
`SourceMap` entry because repeated editor checks append file snapshots.
Consequences: Repeated LSP requests over unchanged overlays keep hover,
definition, and references working while still benefiting from H11 module
reuse. Document symbols are collected from the current surface AST so signature
and body pairs produce one top-level function symbol, data constructors nest
under their type, and class methods nest under their class. Completion,
semantic tokens, code actions, and extension packaging remain later Phase H
work.

## #74 — 2026-07-29 — H15 — Semantic tokens are driver-owned and CST-backed
Context: H15 adds full-document semantic tokens and full/delta LSP requests.
The plan requires tokens to come from recovering parser/compiler artifacts, not
a regex pass, and requires class methods to be visually distinct while also
listing the standard semantic-token categories. `lsp-types 0.94.1` exposes
`augmentsSyntaxTokens` as a client capability, not a server capability field.
Decision: Add driver-owned `SourceSemanticTokenKind`,
`SourceSemanticTokenModifier`, `SourceSemanticTokenModifiers`, and
`SourceSemanticToken`; the driver retains CST-derived syntax tokens from every
loaded project even when parsing or checking fails, then overlays declaration
and resolver artifacts when a checked project is available. Class methods use
the standard LSP `method` token type so they are visually distinct from
top-level functions; symbolic methods such as `(+)` stay `operator` tokens with
semantic modifiers. The LSP crate only converts driver tokens into legend
indexes, relative token deltas, and result-id payloads. Delta requests currently
return one whole-document replace edit against the previous encoded token array;
this is correct and can be optimized later without changing the driver API.
Because `augmentsSyntaxTokens` is not a server option in the typed protocol
crate, Solveig advertises semantic-token full/delta support and legend entries
through `semanticTokensProvider` rather than emitting an unknown capability.
Consequences: Mid-edit files keep useful highlighting from the real CST token
stream, resolved identifiers gain declaration/readonly/default-library
modifiers where available, and LSP state owns only protocol result caches. If a
future LSP crate or editor integration exposes a server-side augmentation flag,
it can be added at the boundary without changing `SourceSemanticToken`.

## #75 — 2026-07-29 — H16 — Code actions are driver-owned quick fixes
Context: H16 adds typed-hole diagnostics and editor quick fixes. The plan
requires code actions to be backed by compiler facts rather than diagnostic
string parsing, while the existing LSP layering from H13-H15 keeps protocol
types at the `solveig-lsp` boundary.
Decision: Add driver-owned `SourceTextEdit` and `SourceCodeAction` payloads.
The frontend collects actions from structured phase data: `HoleInfo`
suggestions for hole fills, resolver `UnknownName` errors plus module API
scans for missing imports, `MissingInstanceMethod` type errors for stubs, and
checked function schemes for inferred type signatures. The LSP advertises
quick-fix code actions and converts driver edits into `WorkspaceEdit`/`TextEdit`
payloads only at the protocol boundary. Typed holes now emit `Severity::Note`,
which renders as CLI advice and LSP information, while the driver still reports
the `Hole` phase so executable compilation stops on unfilled holes.
Consequences: VS Code and other LSP clients can request H16 quick fixes from
`solveig lsp` without relying on the old regex extension. Missing method stubs
intentionally insert `??`, leaving the file with a typed-hole diagnostic rather
than a hard type error. The missing-import quick fix may scan sibling `.sv`
files with a temporary parser session to find unimported modules without
adding them to the compile dependency graph or publishing diagnostics from
unused files.

## #57 — 2026-07-30 — v4 — ARCHITECTURE.md added; driver bloat has a named cause
Context: Phase H shipped a working language server, but `solveig-driver` grew to
~10k lines holding orchestration, ~5k lines of IDE feature logic, the builtin
table and debug dumps, plus 23 `Source*` types. The layering was correct — those
types are protocol-agnostic — but the crate was wrong. Every file arrived there
because `Compilation` lived there.
Decision: ARCHITECTURE.md is added as required reading every session. It states
one sentence of responsibility per crate, the layer stack with a no-upward-
dependency rule, the single position-resolution path, and a three-question
"anti-dumpster test" whose third question is the actual diagnosis: "am I putting
it here because it belongs here, or because this is where my caller happens to
live?" Task R8 extracts `solveig-ide`.
Consequences: A new crate appears in the stack between driver and lsp.
CODE_GUIDE §11 gains "putting code in the crate where the caller happens to
live" as an explicit LLM smell. The starter prompt now requires citing the
owning crate's one-sentence responsibility before adding a module.

## #58 — 2026-07-30 — v4 — Constrained inference is missing; THIH split scheduled
Context: Reviewed independently. `generalize_top_level_type_with_subst`
quantifies existentials from the type only and produces an empty predicate list;
`unresolved_wanteds` errors on anything `entail` cannot discharge; there is no
deferred/retained partition. So `double x = x + x` without a signature is
rejected rather than generalized to `∀a. Num a => a -> a`. The test labelled
"recursive typeclass cases" uses `x == 0`, which forces `Int` and makes the
constraint concrete — the easy case — and `tests/golden/types/checker_api`
gives every definition an explicit signature, so inference was pinned nowhere.
Decision: Task R1 implements THIH's `split` (Jones 1999 §7.4–7.5): partition
zonked wanteds into deferred (variables fixed in the environment), retained
(variables being generalized, which become the scheme's predicates with `EvAbs`
binders on the body), and genuine errors (concrete and unsatisfiable). Add an
ambiguity check. **No defaulting** — ambiguity is always a user-resolved error,
chosen for predictability over convenience. Extend the core linter to reject a
definition whose `Scheme.predicates` and `EvAbs` binders disagree; that rule's
absence is why this reached production. Add `tests/golden/types/inferred/` where
no definition carries a signature.
Consequences: Instance matching is conservative (`match_instance_type` refuses
`TyCon(Int)` against an unsolved evar), so there is no unsound evidence
selection to undo — only a missing step. Some previously-erroring goldens will
start checking; each change must be explained in the PROGRESS entry.

## #59 — 2026-07-30 — v4 — CST losslessness is right; structure is not
Context: Verified against the CST goldens. Every token is placed with a
build-time assert; comments, whitespace and synthetic layout tokens are all
represented correctly. But leading trivia lands inside the innermost node
(`NamePath @33..37` spans `" Int"`), comment attachment is positional accident
(four doc comments at three nesting levels in one golden), single-child wrapper
chains are six to seven deep for a literal or a type variable,
`FunctionOrSignature` conflates two constructs, and there is no
`ParenExpr`/`ListExpr`.
Decision: Tasks R3–R5. Trivia attaches to tokens or to the parent, never inside
a leaf, and node spans are computed from meaningful tokens only. Comment
attachment becomes an explicit build-time pass (rust-analyzer's
`n_attached_trivias` approach). Single-child wrappers are not emitted; `OpChain`
stays flat. `Signature`/`FunctionDef` split; `ParenExpr`/`ListExpr` added. The
CST becomes **spans-only** — interning moves to CST→AST lowering, making
`solveig-syntax` `Session`-free, CST goldens independent of interner state, and
parallel parsing possible later.
Consequences: The trivia and attachment fixes are the *root cause* of the hover
heuristics, so R3/R4 must precede R9 — that ordering is not cosmetic. All ten
CST goldens change; that is the verification.

## #60 — 2026-07-30 — v4 — Position resolution must go through the CST
Context: `hover_token_at` constructs a new `Session`, re-lexes the entire file
and linear-scans tokens on every hover request, while the CST already holds the
tokens and offers `token_at_offset`/`token_parent`/`node_at_offset`. Then
`hover_in_file_id` scores five heuristic sources in priority competition behind
four guard predicates. That explains the long tail of "fix hover quirk" commits.
Decision: ARCHITECTURE.md §6 defines one path — `token_at_offset` →
`token_parent` → walk to nearest AST-bearing node → retained artifact — and
hover, navigation, completion, signature help, semantic tokens and selection
ranges all use it. The re-lex, the throwaway `Session`, the priority scoring and
the guards are deleted (task R9). If the path does not yield what a feature
needs, the fix is to record the missing link at lowering time, never to add a
second lookup strategy.
Consequences: "One implementation per algorithm" becomes explicit in CODE_GUIDE
§7, with the second position lookup named alongside the triplicated kind
unifier as the standing examples.

## #61 — 2026-07-30 — v4 — LSP framework change and robustness fixes
Context: `tower-lsp` is unmaintained (last release 0.20, 2023); the community
fork is `tower-lsp-server` and `async-lsp` is an actively maintained
alternative. `async-lsp`'s documented differences from tower-lsp name two of the
exact problems found here: notifications handled asynchronously (out-of-order
risk), and `&self` request state forcing async locks — which is *why* the server
wraps everything in `Arc<Mutex<ServerState>>` and blocks hover during a check.
Also found: `remember_semantic_tokens` never removes entries (unbounded growth)
while the "delta" always resends everything; `catch_unwind(AssertUnwindSafe)`
around `&mut Compilation` with continued use afterwards, and a panic path that
*clears all diagnostics* so a crash looks like a clean file; whole-project IDE
artifact recomputation on every check; `verify_core: true` per keystroke; no
logging at all; test-only dependencies declared as normal ones.
Decision: Switch to `async-lsp` as part of task R9 rather than separately —
retrofitting snapshots onto tower-lsp is more work than switching. Adopt
`tracing`. R10 covers lazy per-request artifacts, a bounded per-URI
semantic-token cache (or dropping delta support entirely rather than paying for
a fake one), poisoned-workspace rebuild instead of continuing with a
possibly-inconsistent `Compilation`, never clearing diagnostics on failure, and
dependency hygiene.
Consequences: `solveig-lsp` keeps no language knowledge (ARCHITECTURE.md);
everything computed moves to `solveig-ide`.

## #62 — 2026-07-30 — v4 — Register machine and ANF cancelled
Context: Phase O previously held a register-machine task gated on owner
approval, with ANF as its prerequisite.
Decision: Both cancelled by owner decision. The stack machine stays. ANF's
remaining rationale was register allocation; none of green threads, precise
rooting or safe-point placement needs it, because the operand stack is already
an explicit, scanned root. NaN-boxing/pointer tagging is not scheduled either.
Consequences: Phase O is now benchmarks → dictionary specialization →
constrained-function specialization (conditional) → dispatch hygiene →
superinstructions (conditional) → `smallvec` (conditional), with no task
allowed to be marked done without before/after numbers. Superinstructions no
longer need to wait on a machine-model decision.

## #63 — 2026-07-30 — v4 — Packages, with the prelude as an implicit library
Context: The prelude registers under the fake path
`<compiler-prelude>/prelude.list.sv`, which is not absolute, so
`Url::from_file_path` fails and `uri_for_file` returns `None` silently —
goto-definition into `map` cannot open anything and prelude diagnostics cannot
be published. Prelude-ness is decided by string-matching module names, consulted
in six places, so the prelude lives on a parallel code path.
Decision: Phase S introduces `solveig-package` (manifest + layout, depending
only on `solveig-base`), a `PackageId` on every module, and package kinds
`Local | Implicit | Dependency`. `is_compiler_prelude_module` and `PreludeCache`
are deleted; caching becomes per-package, which also caches dependencies.
Prelude and stdlib **ship in `lib/` beside the binary** with real absolute
paths (search order: `SOLVEIG_LIB` → relative to `current_exe` → embedded
fallback). `prelude` stays the small auto-imported package; `std` is importable
but not automatic. Package name is the first module path segment, as today.
Manifests carry a `[language]` section for compiler configuration. Path
dependencies only — no registry, resolution or lockfiles (Backlog).
Consequences: Read-only-ness becomes a package property the IDE honours (rename,
code actions and formatting refuse non-`Local` packages). A cheap intermediate
was considered — giving prelude modules real paths without the package model —
and rejected in favour of doing it once, properly, in Phase S.

## #64 — 2026-07-30 — v4 — Library policy: LIBRARIES.md
Context: The owner asked to prefer well-maintained libraries over hand-rolled
code wherever the work is not Solveig-specific domain logic.
Decision: LIBRARIES.md is authoritative and replaces CODE_GUIDE's short
pre-approved list. Approved crates may be added in the named crate/phase with a
one-line DECISIONS entry; anything else needs owner approval. Newly approved:
`text-size`, `line-index`, `la-arena`, `indexmap`, `ena` (kind unifier only),
`bitflags`, `thiserror`, `camino`, `walkdir`, `pretty`, `toml`+`serde`,
`async-lsp`, `tracing`+`tracing-subscriber`, `insta`, `tempfile`,
`pretty_assertions`, `proptest`, `arbitrary`+`cargo-fuzz`. At point of need:
`crossbeam-channel`, `mio`/`polling`, `smallvec`, `strum`, `anstream`,
`divan`/`criterion`. Rejected with reasons: `rowan`, `salsa`, `gc-arena`, `ena`
for the type checker, parser generators, `anyhow`/`eyre`, `itertools`,
`derive_more`, `once_cell`/`lazy_static`, `dashmap`/`parking_lot`/`rayon`,
`unicode-ident` (deferred), `rstest`/`expect-test`/`similar-asserts`,
serialization crates.
Consequences: Two rejections are load-bearing and must not be revisited
casually. `ena` in the *type* checker would break higher-rank soundness — the DK
context's ordering discipline has no union-find equivalent. `gc-arena` would
require abandoning the Phase I generational-copying design, since its branded
`'gc` lifetimes conflict with the index-based `ObjId` heap that makes precise
rooting and forwarding pointers tractable.

## #65 — 2026-07-30 — v4 — Strict clippy configuration
Context: The owner asked for a strict clippy config to make a coding agent think
twice, referencing Evan Schwartz, "Your Clippy Config Should Be Stricter" (2026).
Decision: CODE_GUIDE §14 adopts the article's selective opt-in with adaptations.
Enabled: the don't-panic group (`unwrap_used`, `panic`, `indexing_slicing`,
`string_slice`, `unreachable`, `todo`, `get_unwrap`, `unwrap_in_result`,
`panic_in_result_fn`), don't-fail-silently, memory, numeric (including
`cast_possible_truncation`), easy-to-avoid, and crucially `allow_attributes` +
`allow_attributes_without_reason` so every suppression is an `#[expect(...,
reason = "...")]`. Deliberately NOT enabled: `expect_used` (the `ice!` message
already documents the invariant, so an `#[expect]` reason would duplicate it)
and `arithmetic_side_effects` (~85% noise per the source article).
Also decided: an **`ice!` macro** in `solveig-base` replaces bare `panic!` for
internal invariants. It is the single suppression point for `clippy::panic`,
which makes ICEs greppable and forces every other panic to be a deliberate
lint failure.
Consequences: `indexing_slicing` will fire widely on arena and stack access.
The prescribed fix is typed accessors that bounds-check once and `ice!` on
failure — not blanket suppression. Every new crate must add
`lints.workspace = true`, since workspace lints are not inherited automatically;
a crate that forgets it is silently unlinted.

## #76 — 2026-07-30 — R1 — Ambiguous inferred constraints do not default
Context: Predicate splitting now lets signatureless definitions retain class
constraints in their inferred schemes. Some retained constraints can mention a
type variable that does not appear in the inferred result type, such as
`show (fromText text)`-shaped code.
Decision: Solveig reports these as `TC0021 AmbiguousConstraints`. It does not
choose a default type, even for familiar classes, because defaulting would make
instance selection less predictable and hide missing annotations.
Consequences: Users resolve ambiguity with a type signature or a narrower
annotation. Concrete unsatisfied constraints remain `TC0013`; inferred
constraints whose variables appear in the result type become scheme predicates
and checked-core evidence binders.

## #77 — 2026-07-30 — R4 — Doc comments attach to CST tokens
Context: R4 needs doc-comment lookup to stop re-scanning neighboring source
spans. Most documented constructs already have suitable CST nodes, but class
method signatures are still direct children of `ClassDef`; R5 owns the
structural split that will give methods their own nodes.
Decision: Store explicit leading/trailing comment attachments in `SyntaxTree`
keyed by the meaningful token they document. CST-to-AST lowering queries those
attachments for the current or previous significant token and then filters for
`-- |` / `-- ^` doc markers. The comment tokens remain ordinary CST children
for byte-exact reconstruction.
Consequences: R4 avoids adding a premature method node or attaching method docs
to the enclosing class node. R5 can lift the same token-keyed attachment to
new method/signature nodes when those nodes exist, and R9 can still use one CST
position path without any doc-comment span scan.

## #78 — 2026-07-30 — R5 — CST library adoption boundary
Context: R5 requires adopting `la-arena` and `text-size` while repairing CST
structure and removing token interning from the CST parse path.
Decision: Add `la-arena` to `solveig-syntax` and store CST nodes in
`la_arena::Arena<SyntaxNode>` behind the existing `CstId` API, so downstream
code keeps typed ids without a broad mechanical churn. Add `text-size` to
`solveig-base` and provide `Span` conversions to/from `TextRange`; keep
`Span { start, end }` public for R5 because replacing every compiler span field
would spill far beyond CST repair.
Consequences: The CST lexer/parser path is session-free and token spans are
interner-independent. A future narrow cleanup can migrate public `Span` fields
to `TextSize` once editor/source-map code is ready for the wider API change.

## #66 — 2026-08-01 — v5 — R5 produced a second parser; R5b repairs it
Context: R5 satisfied every stated acceptance criterion — `Token` is `Copy` and
payload-free, lexer and parser take no `Session`, zero interning below lowering,
literal cooking moved, `text-size`/`la-arena` adopted, and the specified
`lexing_many_identifiers_does_not_touch_session_interner` test written. But
`lowering/` became a second parser: `struct AstLowerer` holds `tokens`, `events`,
`cst: Option<&SyntaxTree>` and `cst_nodes`, with `checkpoint`/`restore`,
`advance`, `peek_kind`, `start_node`/`finish_node`; `lowering/module.rs` and
`parser/module.rs` both define `parse_module_surface`; the `lowering/` tree
mirrors `parser/` file for file, 61 functions against 55. The CST is consulted
only for doc comments, through an `Option`.
Decision: Task R5b. The lowering struct is renamed and reduced to exactly five
fields (`session`, `file`, `source`, `cst: &SyntaxTree` — not `Option` —
`diagnostics`); all methods become `lower_*`; the token cursor, backtracking and
event emission are deleted; lowering becomes a recursive descent over
`SyntaxNode` dispatching on `SyntaxKind`. The end state is expressed as four
greppable facts rather than prose.
Consequences: The root cause was a specification failure, not executor
disobedience — the R5 spec was explicit about the end state of the *lexer and
parser* and silent about the nature of the thing being *created*. Specs from now
on must state what a new component is and is not, in checkable terms.

## #67 — 2026-08-01 — v5 — Name/verb consistency rule added to CODE_GUIDE
Context: `struct AstLowerer` whose primary method was `parse_module_surface()`
was the visible symptom of #66. The name was a lie about what the type did, and
nothing in the guide caught it.
Decision: CODE_GUIDE §1a. A type's name says what it is; its methods are verbs
from that type's domain; if the primary method verb contradicts the type name,
one of them is a lie and the executor must stop and work out which. Includes a
table of type-kind → permitted method verbs → forbidden capabilities (a
`*Lowerer` may not have a cursor, `advance`, `peek`, `checkpoint`, or event
emission), the rule that a lowering pass walks its input rather than re-deriving
it, that backtracking is a parser capability, and a mandatory grep that a new
function name returns exactly one hit across `crates/`.
Consequences: The PROGRESS session-log template gains a "Naming check" line.

## #68 — 2026-08-01 — v5 — Parent CST spans must contain their children
Context: `tests/golden/cst/doc_comments/expected.txt` shows `Module @21..221`
with first children `LineComment @0..20` and `Newline @20..21` — children outside
the parent's span, because the file opens with a comment. R3 correctly stopped
leading trivia from widening a *leaf* node's span, but the containment invariant
is separate and was not stated.
Decision: Task R5b.2. A node's span is the union of its meaningful tokens' spans
and all children's spans. The tree builder asserts containment and non-decreasing
child order at construction time and `ice!`s on violation — structural
invariants checked only by goldens rot.
Consequences: This would have broken R9's position resolution, which descends by
"offset inside node, then recurse": with a leading comment the offset is inside a
child but outside the parent, so descent silently fails. R5b therefore must
precede R9.

## #69 — 2026-08-01 — v5 — One continuation stack; correction of an earlier proposal
Context: The reviewer initially proposed keeping call frames and IO
continuations in two stacks linked by recorded depth, then checked the code and
found `Continuation` is **already** a heterogeneous frame stack — `Halt`,
`CallerFrame`, `PublishGlobalThenHalt`, `PublishGlobalThenResume`. M3's separate
`io_stack`/`io_current` fields are the anomaly, and they exist because the M3
specification asked for them.
Decision: Task I1 merges `IoFrame` into `Continuation` as an `IoBind(Value)`
variant and deletes `io_stack`/`io_current`. This supersedes M3's structure.
`PublishGlobalThenResume` already carries four `usize`s and sets the enum size,
so a 16-byte `Value` variant does not widen it; a `const` size assertion with a
**measured** number guards against future growth.
Consequences: Unwinding for exceptions (Phase P) and interruption (Phase J)
becomes a single pop loop with no cross-structure depth bookkeeping; GC traces
one stack; a future debugger gets one ordered view. Recorded here because the
reviewer asserted the opposite before verifying, and the verification is what
changed the answer.

## #70 — 2026-08-01 — v5 — Phase order changed to prioritise the VM
Context: Owner decision. After Phase R the execution model, not the editor, is
what limits real programs.
Decision: Order becomes `R → I → N → P → J → S → L → T → O`. P precedes J so
channel operations have final `IO e a` signatures. S precedes L so the large new
IO surface is written into `std.*` once rather than into `prelude.*` and renamed.
T and O are last; both are additive and neither blocks anything.
Also locked in Phase I, with rationale recorded so they are not relitigated:
the nursery is an **index-based slot range**, not a bump-pointer arena — costing
roughly 20–30% more nursery memory from fixed-size slots, in exchange for a
collector written entirely in safe Rust and a uniform `ObjId`, which is what
makes precise rooting tractable; and **blackholing of global thunks is required
even single-threaded**, because a process can block on IO while forcing a global
and another can then reach the `Evaluating` slot without a cycle being present.
Consequences: Phases I and J are specified in full now; L is deferred until P's
error model lands, since its entire API surface depends on those signatures.

## #71 — 2026-08-03 — R7 — ena adopted for the shared kind unifier
Context: R7 replaces three hand-written kind unifiers in `data_kind_infer`,
`signature_infer`, and `class_kind_infer`.
Decision: Add `ena` to `solveig-check` for the single shared `KindUnifier`.
`ena` is used only for kind inference union-find and path compression, not for
the higher-rank type checker's ordered DK context.
Consequences: Kind metavariable creation, unification, resolution, and
defaulting live in `kind_unify.rs`; `KindError` is shared there as well, and the
type checker keeps its ordered context unchanged.

## #72 — 2026-08-03 — R7 — Public kind metas are sparse, ena keys are dense
Context: Resolver class-kind seeding can create public `KindMetaId`s near
`u32::MAX`, while `ena` keys are dense table indices.
Decision: `KindUnifier` maps public `KindMetaId`s to private dense `KindVar`s
instead of using the public id as the `ena` index. It also owns the single
structural self-reference guard needed before solving a meta to a recursive
`Kind`, because `ena` cannot inspect Solveig's `Kind` AST values for cycles.
Consequences: Sparse public kind ids cannot trigger huge `ena` table growth,
and no data/signature/class caller owns a duplicate occurs-check algorithm.

## #73 — 2026-08-03 — R10 — Async LSP snapshots and full-only semantic tokens
Context: R10 replaces `tower-lsp`, removes request-time mutable compilation
access, and requires honest semantic-token capabilities.
Decision: `solveig-lsp` uses `async-lsp` and its re-exported `lsp_types`.
Completed checks publish owned `WorkspaceSnapshot`s, and editor requests clone
those snapshots before deriving protocol DTOs. Semantic tokens advertise full
document responses only; result-id caching and fake full-replacement deltas are
removed until a real per-URI delta algorithm exists. The root `solveig lsp`
command initializes `tracing-subscriber`, teeing traces to stderr and to
`SOLVEIG_LSP_LOG` or the OS temp log path.
Consequences: Hovers and other read requests no longer wait on the mutable
`Compilation` lock, failed/panicking checks keep previous diagnostics and
snapshots, and clients are not promised a delta capability the server does not
actually implement.

## #74 — 2026-08-04 — R11 — OPEN QUESTION: GC-stress command scope
Context: R11 adopts the approved test tooling (`insta`,
`pretty_assertions`, `tempfile`, and `arbitrary`/`cargo-fuzz`) and applies the
strict workspace clippy configuration from CODE_GUIDE §14. The clippy cleanup
touched `solveig-vm` and `solveig-lower`, so the runtime-touching GC-stress gate
is required before R11 can be marked done.
Decision: Keep R11 in progress until the owner confirms the intended
GC-stress command. The literal STARTER_PROMPT command,
`SOLVEIG_GC_STRESS=1 cargo test --workspace -p solveig-vm`, enumerates the
root package's integration tests in this Cargo layout, including
`golden_run_cases`; that run was interrupted after several minutes in
`golden_run_cases` and is not recorded as passing. The actual package-scoped VM
stress run, `SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, passes all eight
VM tests in 76.69s.
Consequences: The implementation work remains ready for review, and the VM
stress signal itself is green, but the session log must not claim the literal
starter-prompt command passed. Next session should either update the plan
wording to the package-scoped command with owner approval or make the literal
workspace command feasible under stress.

## #75 — 2026-08-04 — R11 — GC stress is package-scoped and fixed-threshold
Context: The owner confirmed that GC stress should be runnable separately when
needed and lighter than collect-at-every-allocation by default.
Decision: The per-runtime-task command is
`SOLVEIG_GC_STRESS=1 cargo test -p solveig-vm`, not the broader
workspace-shaped command that enumerates root integration tests. Stress mode now
uses a fixed 256-allocation threshold. `SOLVEIG_GC_THRESHOLD=<n>` overrides
that threshold in both normal fixed-threshold mode and stress mode, so
`SOLVEIG_GC_THRESHOLD=1` preserves the old collect-at-every-allocation behavior
for deliberate debugging.
Consequences: Runtime-touching tasks get a practical GC-stress gate that still
forces many collections. CI or phase gates can still choose broader stressed
integration runs explicitly, but they are no longer implied by the per-task VM
package command. This resolves DECISIONS.md #74.

## #76 — 2026-08-11 — Owner request — Top-level equation groups
Context: The owner requested Haskell-style top-level equations before Phase I
because they make Prelude and user programs substantially clearer than spelling
every multi-argument branch as an explicit `case`.
Decision: Solveig supports repeated top-level function equations with pattern
parameters. Equations for the same function must be adjacent, must all have at
least one parameter, and must use the same arity. A single simple variable-only
definition remains the ordinary lambda-shaped core form; a grouped or
pattern-parameter definition resolves to one checked `TermExpr::Match` with one
scrutinee per function argument, then lowers to nested ordinary `case`
expressions. Repeated pattern binders are rejected in both equation parameters
and case arms. Class/default methods, lambda parameters, `let` patterns, and
`do` bind patterns remain out of scope for this step.
Consequences: Existing single-definition functions keep their old core shape
and editor behavior, while equation groups share the existing pattern checker,
coverage checker, and runtime case machinery. New editor facts cover equation
patterns and bodies so hover/completion behavior stays aligned with ordinary
case patterns.

## #77 — 2026-08-11 — I2 — la-arena adopted for runtime process identity
Context: I2 splits one process from shared runtime state and requires a typed,
dense process table whose identities remain stable while the active process is
taken out for an interpreter step.
Decision: Add the plan-approved `la-arena` dependency to `solveig-vm` and use
`Idx<Process>` as `ProcessId`. The arena retains a same-id empty placeholder
while `run(&mut Runtime, &mut Process)` executes, avoiding `RefCell` and keeping
all inactive processes available to root enumeration.
Consequences: Process identity is an opaque typed index with no data encoded in
its bits; the scheduler can grow the arena without parallel id tables, and GC
traces the active process plus every process still resident in the arena.

## #78 — 2026-08-11 — I2 — IO subsystem ownership starts when I8 implements it
Context: I2's illustrative `Runtime` shape names an `IoSubsystem`, but the live
runtime still performs synchronous IO through caller-borrowed streams, while I8
is the task that defines the worker pool, request table, and completion queue.
Decision: I2 keeps the existing short-lived `IoRuntime` stream adapter outside
the owned `Runtime` and does not add an empty `IoSubsystem` placeholder. I8 will
add the owned subsystem when its state and invariants exist. I2 still defines
`RequestId` and `BlockReason::Io` as the process-state boundary required by the
locked runtime split.
Consequences: `Runtime` owns every shared state object that exists after I2,
without a zero-behavior abstraction added solely to match a future field name;
I8 remains responsible for moving blocking IO behind the scheduler.

## #79 — 2026-08-11 — I3 — Measured heap slots are 48 bytes
Context: The I3 plan requires measuring `HeapObject` before fixing the copying
collector layout and parenthetically expected `Data2` to be the largest
variant.
Decision: Keep the locked uniform-slot design, using the measured
`size_of::<HeapObject>()` rather than the estimate. On the current
`aarch64-apple-darwin` target `HeapObject` is 48 bytes; `PartialApp` and
`IoAction` each occupy 46 bytes including the discriminant and determine the
slot size, while `Data2` occupies 38 bytes. `Forwarded(ObjId)` fits without
widening the enum.
Consequences: The safe, index-based collector design is unchanged, but nursery
byte sizing and future performance comparisons use the measured 48-byte slot
baseline and do not attribute it to `Data2`.

## #80 — 2026-08-11 — I4 — The explicit threshold controls minor collection only
Context: Before I4 there was one mark-sweep collection cadence, so decision #75
made `SOLVEIG_GC_THRESHOLD` override that one threshold. With a generational
heap, applying `SOLVEIG_GC_THRESHOLD=1` to both generations marks the entire
growing old heap after every allocation and makes live allocation workloads
quadratic.
Decision: `SOLVEIG_GC_THRESHOLD=<n>` overrides the nursery allocation limit and
therefore the minor-collection cadence only. `SOLVEIG_GC_STRESS=1` uses a fixed
256-promotion major threshold as well as a 256-slot nursery. Outside stress
mode, major collection starts after 32,768 promotions and subsequent thresholds
are four times the greater of the live old-generation size and 65,536 slots.
This supersedes decision #75 only where it said the explicit threshold also
overrides major collection.
Consequences: `SOLVEIG_GC_THRESHOLD=1` still exercises relocation at every
allocation safe point without repeatedly walking the whole old generation.
Stress mode continues to force both many minor collections and frequent major
collections.

## #81 — 2026-08-11 — I4 — Restore blackholing in the Phase I tracker
Context: `PHASE_I_VM_CORE.md` defines blackholing as I5 and numbers preemption
through documentation as I6–I10. The Phase I checklist in `PROGRESS.md` omitted
blackholing and retained the older I5–I9 numbering, despite the starter prompt
making phase ordering load-bearing.
Decision: Correct the Phase I checklist to match the current phase file:
blackholing is I5, followed by preemption I6, scheduler I7, blocking IO I8,
debugger hooks I9, and VM documentation I10.
Consequences: The first task after I4 is blackholing global thunks; scheduler
work cannot begin before its waiter and owner-failure semantics exist.

## #82 — 2026-08-11 — I5 — Global failures are cached and propagated transitively
Context: A process blocked on one blackhole may itself own outer globals. If
the inner owner fails and only its immediate waiters are failed, those outer
slots remain permanently `Evaluating` and strand their own waiters. A separate
per-process ownership list would duplicate the existing
`PublishGlobalThen*` continuation frames.
Decision: `GlobalSlot::Evaluating` records one owner and its waiter list, and
`GlobalSlot::Failed` caches the owner’s `RuntimeError`. On process failure, use
the single continuation stack to find every global owned by that process, fail
those slots, and repeat for each failed waiter until the ownership chain is
exhausted.
Consequences: Owner failure cannot leave nested blackholes behind, existing and
future requesters observe the same error, and process state does not gain a
second blackhole-ownership stack. No dependency is added; this is
Solveig-specific runtime state-machine logic.

## #83 — 2026-08-11 — I6 — A 4,096-reduction deterministic quantum
Context: Decision #39 deferred the default reduction budget until the
preemption path existed and could be measured. A yielded process must also
stop with bytecode and native-builtin state fully represented in VM roots and
continuations.
Decision: Use 4,096 reductions by default, overridden by a positive `u32` in
`SOLVEIG_REDUCTIONS`. Calls, taken backward jumps, and allocation paths consume
through the single `Interpreter::safe_point`; the instruction or atomic native
builtin that exhausts the budget finishes publishing its state before `run`
returns `Yielded`. Yielded processes rejoin the strict FIFO run queue at the
back. `SOLVEIG_SCHED_DETERMINISTIC=1` pins this policy and is idempotent in I6
because no alternative scheduler policy exists yet.
Consequences: On the five-million-call tail-loop fixture, budgets 4,096,
65,536, and `u32::MAX` each took 1.54 seconds of test time; 256 also measured
1.54 seconds but crossed the scheduler boundary sixteen times as often. The
smallest no-regression candidate bounds future preemption latency. Low-budget
tests cover call, backward-jump, allocation, IO callback, and FIFO resumption.
No dependency is added; this is Solveig-specific interpreter control flow.

## #84 — 2026-08-11 — I7 — Opaque thread handles and scheduler-owned failures
Context: `spawn : IO () -> IO ThreadId` needs a language-visible result without
making process identity an integer API, and non-main failures must be reported
without aborting main or bypassing captured/streamed IO.
Decision: Add `ThreadId` as an opaque compiler primitive type represented by
`Value::ThreadId(u32)`, where the payload is the corresponding `ProcessId` arena
index. No constructor, conversion, equality instance, or numeric operation is
exported. The single FIFO scheduler owns process terminal handling: main finish
drops the runtime and kills other processes, main failure returns its error,
and non-main failure writes `thread <id> failed: <error>` through the runtime's
stderr stream before retiring that process. `IoEvalResult` captures stderr as a
separate field; streaming execution writes it to the host stderr.
Consequences: Thread handles can be returned and later extended without
committing the language to arena internals. Tests can assert non-main reporting
without conflating stdout and stderr, while all pre-I7 stdout goldens remain
byte-identical. No dependency is added: the existing `la-arena`, `VecDeque`,
process state, and IO stream adapter provide the required mechanisms.

## #85 — 2026-08-11 — I8 — Scoped standard-library IO worker queues
Context: Blocking host calls must leave the scheduler thread, but workers may
not retain VM values or heap references. The plan approves `crossbeam-channel`
only if the scheduler needs selection; timer deadlines do not arrive until
Phase J. Caller-provided stdin/stdout streams are borrowed rather than
`'static`, and terminal operations must retain deterministic submission order.
Decision: `solveig-vm` owns four scoped IO workers. Each worker has one
standard-library `mpsc` request receiver and all workers clone one completion
sender, so the scheduler can block or drain through a single receiver without
selection. Terminal reads/writes use worker zero in FIFO order; file operations
round-robin across the other three. The reusable request table maps
`RequestId` to `ProcessId`; workers receive owned paths/text and return plain
Rust results. Borrowed streams use a VM-runtime `Mutex`; the heap remains
single-threaded and is accessed only when the woken process converts its result.
Consequences: No package is added at I8. The scheduler waits without spinning
when outstanding IO is the only possible progress and reports `all threads are
blocked forever` when none exists. Scoped workers are joined before a
library-backed execution call returns; an already-running host call may finish
after main has logically killed remaining Solveig processes, but its completion
cannot re-enter the dropped runtime. Because I8 runs other processes while
main's output is blocked, the `spawn_main_exit` golden now observes a child
output submitted and completed before main resumed to finish; this is an
authorized consequence of I8 rather than a change to the locked exit rule.

## #86 — 2026-08-11 — I9 — Permanent source tables and honest tail-call frames
Context: Bytecode previously discarded checked expression spans, and `Process`
kept call boundaries only in private continuations. Reconstructing locations
from final bytecode would be unreliable because closure conversion, dictionary
lowering, and tail-call lowering change expression shape. Existing tail-call
instructions deliberately reuse a physical frame.
Decision: Pair checked spans with their module `FileId` in the driver and carry
them through `IRExpr::Located` and `CCExpr::Located`. Every bytecode `Chunk`
always builds one `Option<FileSpan>` table entry per instruction; `None` is the
honest value for synthetic code, never an omitted row. Expose a read-only
`ProcessFrame` walk over the current frame and caller-bearing continuations.
Retain tail-call frame reuse and document that eliminated logical frames cannot
be displayed or stepped out through without future metadata or a debug mode.
Consequences: A future debugger can resolve bytecode offsets and inspect a
yielded process without reverse-engineering compiler transformations or adding
a second stack. It must still add scheduler-owned pause/breakpoint/step state,
stable stopped-value handles, source-map conversion, and DAP transport. No
package is added; these hooks are compiler metadata and existing VM state.

## #87 — 2026-08-11 — plan — Defer the REPL until after P and J
Context: The existing order put Phase N before the breaking `IO e a` migration
and before J's general interruption/masking machinery. That would make the
REPL's retained runtime, error display, and Ctrl-C path target transitional IO
and interruption semantics, then require migration during P/J. P and J do not
depend on a REPL, while J explicitly depends on P's final public signatures.
Decision: Change the active order from `I → N → P → J` to
`I → P → J → N`. Phase N remains planned and is marked inactive only until J
is complete. P still precedes J; no J task may be started against unary `IO`.
Consequences: P1 is the first active unfinished task after Phase I. J2's single
safe-point interruption and masking mechanism will later serve N2 Ctrl-C, and
the REPL will be implemented once against the final error/concurrency model.
No code or dependency changes result from the reorder itself.

## #88 — 2026-08-11 — P2 — Keep the error taxonomy out of the compiler migration
Context: P2 must make `IO` binary and give the VM a typed-failure
representation, while P3 explicitly owns `Never`, the closed `IOError` ADT,
`Task`, error handlers, and the final public primitive signatures. Moving
those declarations into P2 would collapse two tasks; inventing a temporary
error ADT would create an API that is immediately deleted.
Decision: In P2, `pureIO`, `bindIO`, and the existing primitive wrappers
quantify an abstract error parameter, and migrated executable fixtures
instantiate it with `()`. `IoAction::Fail(Value)` is an internal runtime
representation with no source-level constructor yet. Existing host IO
failures remain `RuntimeError` until P3 maps each one to its closed `IOError`
constructor and exposes `catchError`/`mapError`. The driver recognizes every
fully applied `IO e a` entry; P3 narrows the conventional entry signature to
`Task ()`.
Consequences: P2 proves kinding, entry detection, GC tracing, and bind
short-circuiting without pre-empting P3's language API. P3 must replace the
temporary `IO () a` fixture annotations with `Task a` or accurate
`IO Never a`/`IO IOError a` signatures and must not leave host failures in the
defect channel.

## #89 — 2026-08-11 — P3 — Cleanup frames precede defect and interruption delivery
Context: P3 introduces `bracket`/`finally`, but defect unwinding is P4 and
interruption plus the `mask` required to close the acquire/install race is J2.
Claiming either later guarantee in P3 would be false. Solveig also has no
subtyping or variance, so giving contextually infallible primitives only an
`IO Never a` result would make them unusable inside `Monad (IO e)` without a
second widening primitive.
Decision: P3 adds `IoFinally` and `IoRestore` to the one continuation stack and
fully implements cleanup after success and typed failure. P4 must make defect
unwinding execute the same cleanup frame, and J2 must use its required masking
mechanism when installing and executing it; their existing acceptance tests
remain the point where those guarantees become true. `pureIO`, `getArgs`, and
the parent side of `spawn` quantify a contextual error parameter because those
operations construct no typed failure; terminal and file operations use the
closed `IOError` exactly. `spawn` keeps the child and parent error parameters
independent because a child failure is reported at the child process boundary,
not propagated through the successful parent spawn action.
Consequences: P3 does not add a second handler stack or steal P4/J2's channels.
Typed cleanup is operational now, and the retained runtime frame is the single
hook later unwinding/delivery extends. `Never` remains the explicit empty error
type for closed infallible APIs, while universally quantified primitive errors
provide the variance-like contextual use required by existing type-system
features. No dependency is added.

## #90 — 2026-08-11 — P4 — Closed defect values and managed exhaustion limits
Context: P4 requires `catchDefect` to distinguish explicit errors, division by
zero, and stack/heap exhaustion. Solveig has no host exception hierarchy, and
an actual allocator abort cannot safely allocate a catch payload. Strict
evaluation also means a scope cannot catch work performed while its own action
argument is still being constructed.
Decision: The Prelude exposes a closed `Defect` ADT with `Error String`,
`DivisionByZero`, `StackExhausted`, and `HeapExhausted`, plus
`catchDefect : IO e a -> (Defect -> IO e a) -> IO e a`. The VM carries a
private `DefectKind` tag inside `RuntimeError` during pure evaluation, converts
it to the corresponding heap value only at an installed defect/cleanup frame,
and never treats infrastructure failures as catchable. Managed stack and
heap-object ceilings provide deterministic exhaustion before host allocation
failure; `SOLVEIG_STACK_LIMIT` and `SOLVEIG_HEAP_LIMIT` may lower them for
tests. Heap exhaustion performs a full collection first and roots cleanup and
handler values across the recovery collection.
Consequences: One continuation stack orders calls, global publication,
typed-error handlers, defect handlers, and cleanup. A spawned uncaught defect
is reported at that process boundary and does not fail its parent. Tests place
pure defecting work inside executed bind/use callbacks because an eager defect
raised while constructing the protected action necessarily precedes scope
installation. No dependency is added.

## #91 — 2026-08-12 — J1 — Channel construction and close semantics
Context: The J1 phase text gives `newChan` and `newBoundedChan` an `IO Never`
result, but the newer locked decision #89 explains that Solveig has no
subtyping or variance with which to widen such an action inside `IO e` code.
The phase also leaves `tryRecv` on a closed empty channel and repeated close
implicit. A non-positive or larger-than-`u32` bounded capacity cannot inhabit
the constructors' typed error parameter without making construction awkward
to compose.
Decision: `newChan : forall e a. IO e (Chan a)` and
`newBoundedChan : forall e a. Int -> IO e (Chan a)` follow decision #89's
contextual-error rule. An invalid bounded capacity raises an `Error` defect
when the construction action is performed. Closing is idempotent and preserves
queued values. Once the queue is empty, `recv` and `tryRecv` both fail with
`ChannelClosed`; `send` on a closed channel also fails with `ChannelClosed` as
already locked by the J1 plan.
Consequences: Channel construction composes directly in `Task` and custom
`IO e` programs without a widening primitive. `tryRecv` distinguishes open
empty (`Nothing`) from permanently closed (typed failure), while all operations
share one close state and one error constructor. No dependency is added.

## #92 — 2026-08-12 — J2 — Interruptible masks and cancellable registrations
Context: J2 requires scoped masking but leaves the public shape of mask
restoration, dead-thread kills, worker cancellation, and
`uninterruptibleMask` open. Its requested sleep-cancellation test also names
the timer operation that J3 explicitly owns, so no timer registration exists
yet. A host IO call already running on a worker cannot be forcibly stopped
safely by the single-threaded VM.
Decision: Expose `mask : IO e a -> IO e a` and keep the one-level restoration
operation private to Prelude composition. Masks use a nested depth; runnable
delivery is deferred, while channel and worker operations that actually park
remain interruptible. `killThread` is asynchronous and treating an unknown or
already stopped thread as success makes cleanup races idempotent. Cancelling a
worker request replaces its process owner with a tombstone, so the eventual
plain-Rust completion only frees the slot. Do not expose
`uninterruptibleMask`: `bracket` needs masked acquisition and cleanup plus
restoration around use, but an unkillable blocking cleanup would add a stronger
and hazardous guarantee. J3 must connect timer waiters to the same interruption
path and add the specified sleep test when `sleep` exists.
Consequences: `finally` and `bracket` install cleanup without an interruption
window, cleanup begins masked, and a later interruption may still stop cleanup
at an indefinitely blocking operation. Interruption remains separate from
typed errors and defects, and host workers never retain a live process owner
after cancellation. J2 adds no dependency and does not pull timer machinery
forward from J3.

## #93 — 2026-08-12 — J3 — Standard-channel timer selection and virtual capture time
Context: J3 needs the scheduler to wait for either a worker completion or its
earliest timer, and `crossbeam-channel` is approved only if the standard
library cannot express that wait. It also leaves non-positive `sleep`
durations and the activation boundary for virtual time implicit. Golden and
library capture tests do not consistently enter through the CLI environment.
Decision: Keep the existing standard `mpsc` worker channel and use
`Receiver::recv_timeout` with the earliest monotonic deadline; no package is
added. The scheduler owns one ordered timer queue whose clock is either elapsed
`Instant` time or logical milliseconds. Captured execution always uses logical
time, and `SOLVEIG_SCHED_DETERMINISTIC=1` selects it for streamed/CLI execution.
When nothing is runnable, logical time advances directly to the next deadline.
Positive sleeps park; zero and negative sleeps complete immediately. Timer
entries are ordered by deadline and then process identity, and interruption
removes the exact entry before waking a sleeping process.
Consequences: Production execution can wait on IO and timers without polling,
while tests never sleep or assert wall-clock duration. Timer semantics are
deterministic under simultaneous deadlines, J2's blocked-sleep acceptance case
is now covered, and `Cargo.toml`/`Cargo.lock` remain unchanged.

## #94 — 2026-08-12 — J4 — OPEN QUESTION: exact child-defect propagation needs a primitive
Context: J4 locks `race` and `concurrently` to propagate a failing child and
says to stop if the J1–J3 primitive set cannot express that contract. A Prelude
worker can capture a typed `e` with `catchError`, send it through a private
channel, and re-raise it in the parent with `failIO`. It can likewise capture a
`Defect` value with `catchDefect`, but the public and primitive APIs have no
operation that resumes defect unwinding from that value. The only raiser,
`error : String -> a`, creates `Error String` and cannot preserve
`DivisionByZero`, `StackExhausted`, or `HeapExhausted`. Letting an uncaught
worker defect terminate without sending an outcome can block the structured
parent forever, and converting every case to `Error` would blur the defect
channel that decision #53 keeps distinct.

Decision: OPEN QUESTION: may J4 add a private
`prelude.prim.raiseDefectIO : forall e a. Defect -> IO e a` primitive? The
recommended implementation adds one inert IO action whose execution feeds the
existing heap `Defect` value back into the existing defect-unwind path. It does
not add a second exception mechanism or a public Prelude wrapper. The rejected
alternative is to weaken structured combinators to propagate only typed
errors, because that contradicts decision #38 and permits a child defect to be
lost or to strand its parent.

Consequences: J4 is blocked before implementation until the owner approves the
minimal private primitive or explicitly changes the child-failure contract.
No dependency is implicated. If approved, J4 owns the primitive addition and
must cover exact propagation of all four `Defect` constructors as well as the
ordinary success, typed-failure, cancellation, and virtual-time paths.

Resolution (2026-08-12, owner-approved): Add the recommended private primitive.
It is one inert `IoAction::RaiseDefect` whose execution calls the existing
heap-value defect-unwind path; no public `prelude.builtins` wrapper or new
handler mechanism is exposed. Structured workers send captured defects through
private channels and the parent re-raises the exact value. Spawned children
inherit the parent's mask depth, as in the asynchronous-exceptions fork rule,
and `withThread` restores masking only after its child has published a
two-consumer cleanup-installation handshake. Because `killThread` is
asynchronous, release also waits for the child's `finally` acknowledgement
before leaving the scope. This preserves exact defect constructors and makes
the no-outliving rule true at scope return. Tests cover every closed `Defect`
constructor, typed failure, interruption, cleanup, and virtual-time timeout.
No dependency is added.

## #95 — 2026-08-12 — J5 — OPEN QUESTIONS: socket readiness and the Bytes boundary
Context: J5 requires many green processes to block on different TCP sockets and
explicitly requires measuring the Phase I offload path before implementation.
The current `IoSubsystem` has four fixed OS workers. A blocking socket request
holds one worker until completion. The planned many-client test uses 16
simultaneous waiters, four times the available capacity. The smaller in-program
echo shape already needs five concurrent waits for two active connections: one
`accept`, two server `recvBytes`, and two client `recvBytes`. If four of those
block, the fifth operation that supplies progress can be queued behind them.
No finite increase to `IO_WORKER_COUNT` removes that dependency cycle.

The J5 API also requires `sendBytes` and `recvBytes`, while the plan assigns the
compiler-known immutable `Bytes` type to L2 and the implementation currently
has no such type. Using `String` as a temporary byte buffer would violate the
locked distinction between UTF-8 text and arbitrary bytes; implementing socket
operations before their actual public payload type would create throwaway API.

Decision: OPEN QUESTION: approve `mio` for `solveig-vm` and let J5 introduce
the minimal compiler-known immutable `Bytes` value plus `stringToBytes`,
`bytesToString`, `bytesLength`, `bytesIndex`, `bytesSlice`, and `bytesAppend`?
The remaining L2 file/handle byte operations stay in L2. The recommended poller
is `mio`: it provides typed non-blocking TCP sources, safe registry operations,
and portable readiness notification without introducing an async runtime. One
socket subsystem and side table keyed by `SocketId` would own the poller,
sockets, pending operations, and readiness completions; it would feed the
existing scheduler blocking/wakeup path rather than add a second scheduler.

Consequences: J5 remains blocked before implementation. If approved, Cargo
gains one direct `mio` dependency with the OS polling and networking features,
J5 owns the `Bytes` representation and conversion surface needed by sockets,
and L2's scope narrows to byte-oriented handle and file operations. If either
choice is rejected, the owner must select a scalable readiness mechanism and a
non-temporary byte payload ordering before the TCP API can be designed.

Resolution (2026-08-12, owner-approved): Use `mio` for the VM-owned TCP
readiness subsystem and move the immutable `Bytes` representation plus its pure
conversion/inspection operations into J5. L2 retains byte-oriented file and
handle operations. The socket subsystem must remain an input to the existing
scheduler, not become a second scheduler, and no async runtime is introduced.

## #96 — 2026-08-12 — J5 — Port-zero listeners return their assigned port
Context: J5 requires an echo server and client in one Solveig program with the
listener bound to port zero. The historical API shape returned only `Socket`
from `listen`, leaving the client no operation through which to discover the
OS-assigned port. Adding a separate `socketPort` primitive would expand the
surface solely to repair that omission.
Decision: `listen : Int -> Task (Pair Socket Int)` returns the listener and its
actual bound port. The other operations retain their historical shapes:
`connect : String -> Int -> Task Socket`, `accept : Socket -> Task Socket`,
`sendBytes : Socket -> Bytes -> Task ()`, `recvBytes : Socket -> Int -> Task
Bytes`, and `closeSocket : Socket -> Task ()`. J5 listeners bind IPv4 loopback;
`connect` accepts an IP literal or `localhost`, while DNS remains out of scope.
Consequences: Port-zero programs are hermetic without a seventh socket
primitive, and the test can pass the returned port directly to in-program
clients. Public docs must state the loopback and host-resolution boundary.

## #97 — 2026-08-12 — J6 — Downloader uses hermetic plain HTTP
Context: J6 requires a concurrent downloader example, but almost all public
internet resources require TLS. Adding TLS would introduce certificate,
verification, and error-surface decisions that are not needed to validate the
Phase J concurrency machinery, while calling an external server would make the
golden nondeterministic and network-dependent.
Decision: Owner-approved option 1 from PHASE_J_CONCURRENCY.md. The downloader
uses HTTP/1.0 over the J5 TCP API against a loopback server spawned inside the
example itself. The example exercises a bounded-channel worker pool, multiple
resources, response processing, deterministic progress reporting, and a
deliberate HTTP failure converted to a typed `IOError` and recovered with
`catchError`. No TLS or HTTP dependency is added.
Consequences: The J6 golden is hermetic and validates Solveig's own networking
and structured-concurrency path without internet access. General HTTPS,
certificate validation, redirects, chunked transfer encoding, and production
HTTP parsing remain explicitly out of scope; a later networking/library task
may add them as a coherent surface rather than hiding them in this acceptance
example.

## #98 — 2026-08-13 — J6 follow-up — Real HTTP default with hermetic test mode
Context: After accepting J6, the owner asked that the user-facing downloader
actually fetch internet content concurrently while preserving deterministic
tests and preventing generated downloads from accumulating. `connect` accepts
only an IPv4 literal or `localhost` by decision #96. Hard-coding a public IP is
unstable, while resolving on the scheduler or the single readiness thread can
block unrelated green threads or every socket.
Decision: Owner-approved revision of decision #97. The example resolves
`neverssl.com` and performs four concurrent plain-HTTP requests by default. It
retains the in-program server behind `--local`, and the golden runner selects
that mode through the example's `args.txt`. Add
`resolveHost : String -> Task String`; the inert action copies its host string
at a safe point, performs standard-library DNS on the existing blocking IO
pool, and returns one IPv4 literal for `connect`. Resolution failures map to a
dedicated `ResolveHostError String`. No package or async runtime is added.
Generated bodies replace four fixed files in the example's ignored
`downloads/` directory. Each complete HTTP response is capped at one megabyte,
and each request has a five-second real-time timeout.
Consequences: The interactive demo uses real DNS and internet TCP concurrency,
while CI remains network-independent and byte-for-byte deterministic. Repeated
runs cannot increase the managed output beyond four files and four megabytes.
The example remains an intentionally small HTTP/1.0 client: public content is
untrusted and unencrypted, and TLS, redirects, chunked decoding, IPv6
selection, and production HTTP semantics remain out of scope.

## #99 — 2026-08-13 — L1 — Handle modes, buffering, and worker ownership
Context: L1 fixes `Handle` as an abstract compiler-known type but leaves the
Prelude constructors for `IOMode`/`BufferMode` and the host-resource ownership
layout open. The API needs convenient defaults, explicit performance control,
same-handle ordering, cross-handle concurrency, and no descriptor in the GC
heap. A single globally locked handle table would serialize unrelated files;
placing descriptors in `Value` or heap objects would violate VM ownership and
the explicit-close contract.
Decision: `IOMode` is `ReadMode | WriteMode | AppendMode | ReadWriteMode`.
`BufferMode` is `NoBuffering | LineBuffering | BlockBuffering (Maybe Int)`,
where `Nothing` selects the 8 KiB runtime default and `Just size` requires a
positive byte count. `ReadWriteMode` opens an existing file without truncating
or creating it. `HandleId` is a monotonic opaque identity; `IoSubsystem` keeps
its handle-to-worker routing side table and each blocking worker owns the file,
logical position, buffers, and open/closed state for handles routed to it.
Standard input, output, and error have fixed identities on separate workers.
All operations for one handle use that worker's FIFO request channel; newly
opened files are distributed across the bounded pool. Files and redirected
standard streams default to block buffering, terminal output to line
buffering. `printStr` explicitly flushes to retain prompt behavior.
Consequences: No handle resource or descriptor enters `Value`, `HeapObject`, or
GC tracing. GC never closes handles; `hClose` and Prelude `withFile` own
lifetime. Different handles can make progress concurrently up to the bounded
worker count without per-operation OS thread creation, while same-handle
ordering is structural. The API adds no dependency or async runtime. Host
errors map to operation-specific closed `IOError` constructors, and direct
handle writes expose buffering control without changing existing `printStr`
observability.

## #100 — 2026-08-13 — L2 — Byte reads are bounded chunks with explicit decoding
Context: L2 names `hGetBytes` but does not specify its count argument, short-read
behavior, interaction with handle buffers, or whether byte operations need a
parallel error hierarchy. A practical streaming API must bound allocation,
preserve the logical position when mixed with text operations, and keep invalid
UTF-8 representable until a program explicitly asks to decode it.
Decision: `hGetBytes : Handle -> Int -> Task Bytes` reads at most a
non-negative byte count, returns a shorter chunk at EOF (or when `stdin`
supplies one), and returns empty bytes at EOF or for zero. Negative or
host-unrepresentable counts raise `ReadHandleError`. `hPutBytes` shares the
handle's existing byte buffer, including newline-byte line flushing. Whole-file
byte operations are strict and use the existing operation-specific
`ReadFileError`/`WriteFileError`; handle byte operations similarly use
`ReadHandleError`/`WriteHandleError`. No operation decodes or translates bytes,
and `bytesToString` remains the explicit fallible UTF-8 boundary.
Consequences: Text and byte operations can safely share a handle and position;
regular files fill a requested chunk unless EOF intervenes, while embedded
standard input may legally return early. The public error algebra does not gain
duplicate byte-only constructors, but every host failure still maps to its
specific file-read, file-write, handle-read, or handle-write variant. The L2
surface reuses J5's immutable `Bytes`, the L1 worker ownership/offload path, and
existing buffers, adding no package or runtime dependency.

## #101 — 2026-08-13 — L3 — Environment and cwd are runtime-local
Context: Rust's host environment and current directory are process-global,
while Solveig runs blocking workers and may embed multiple runtimes. Mutating
either global from `setEnv` or `setCurrentDirectory` would race with unrelated
work and make path resolution nondeterministic. L3 also leaves program-name,
directory-order, and modification-time units unspecified.
Decision: Each `IoSubsystem` snapshots UTF-8 environment entries and a
canonical project-root cwd at startup. Environment mutation changes only that
map; captured child processes inherit it when process support is added in the
next L3 slice. Every relative file path resolves against the runtime-local cwd,
and successful cwd changes install a canonical directory after worker
validation. `getProgName` is the project directory basename until Phase S
manifests define executable identity. Directory entries are lexically sorted,
and modification time is signed nanoseconds since the Unix epoch. Potentially
blocking filesystem calls use the bounded worker pool; missing existence
queries return `False`, while other failures use operation-specific `IOError`
constructors.
Consequences: Environment and path behavior is safe for concurrent workers and
independent embedded runtimes without adding a dependency or OS thread per
operation. Results are deterministic where the host permits it. Non-UTF-8
environment entries are omitted; non-UTF-8 directory entries and timestamps
outside `Int` become typed errors. Process capture can reuse the exact map and
cwd rather than introducing a second source of runtime configuration.

## #102 — 2026-08-13 — L3 — Process capture is shell-free and strict UTF-8
Context: L3 specifies capture-only `runProcess` but leaves `ProcessResult`,
lookup, environment/cwd inheritance, stdin, non-zero status, signal status,
encoding, memory, and cancellation behavior open. A shell wrapper would make
argument handling and tests platform-dependent, while byte output would require
a larger public surface than the specified result.
Decision: `ProcessResult` is `MkProcessResult Int String String` in exit-code,
stdout, stderr order, with named pure accessors. `runProcess` invokes
`Command::output` directly on the existing bounded pool, closes stdin, and
copies the runtime-local environment and logical cwd. Bare names use host PATH;
relative paths with components resolve against the logical cwd. Non-zero exit
is a successful result, a missing platform exit code becomes `-1`, and both
streams decode strictly as UTF-8. Spawn, wait, and decoding failures become
`RunProcessError program message`. Cancellation uses the existing blocking
request tombstone and does not synchronously kill a child already running on a
worker. Capture is strict and therefore unsuitable for unbounded output.
Consequences: Argument boundaries are portable and injection-resistant, tests
can invoke the current Solveig executable without Unix commands, and process
configuration has one runtime source of truth. Binary or streaming subprocess
IO remains the explicit backlog item. No dependency or per-call worker thread
is added.

## #103 — 2026-08-13 — L3 — Program exit is a distinct main-thread outcome
Context: Calling the host exit function from a primitive would skip Solveig's
cleanup stack, make embedded execution untestable, and prevent the scheduler
from cancelling siblings. Encoding exit as `IOError`, `Defect`, or
`Interruption` would let the wrong handlers observe it or conflate synchronous
intent with asynchronous cancellation. L3 also requires open handles to flush
before the host status becomes observable.
Decision: `exitWith` builds an inert action carrying the full Solveig `Int`.
Performing it produces a distinct `ExitStatus`/`StepOutcome::Exited` and unwinds
past typed-error and defect handlers through masked `IoFinally` cleanup. A
cleanup failure or defect replaces the exit. An exit escaping a spawned thread
retires only that thread; one escaping main interrupts every live sibling once,
drains their cleanup, and returns the status through the VM and driver to the
CLI. Runtime teardown closes worker queues, and every worker flushes all open
output handles even if the completion receiver has closed. The CLI narrows the
status to the host's 32-bit code; 0 through 255 are the portable range.
Consequences: `finally` and `bracket` remain reliable on explicit exit, ordinary
handlers cannot accidentally suppress termination, exact CLI status is
testable without terminating an embedding process, and spawned cleanup cannot
be killed by repeated shutdown requests. Uncancelable blocking host calls can
still delay scoped worker join, and shutdown flush errors are best effort
because no typed caller remains to receive them. No dependency is added.

## #104 — 2026-08-13 — L4 — Clock readings share scheduler time and nanosecond units
Context: L4 fixes monotonic time to nanoseconds but leaves the system-time unit,
overflow behavior, and deterministic execution semantics open. A second
monotonic origin would drift from timer deadlines, while reading the host wall
clock in goldens would violate the exact-output testing rule. The public result
is `Int`, so both epoch and long-running elapsed values need defined range
behavior.
Decision: `getMonotonicTime` and `getSystemTime` are inert, operationally total
queries with polymorphic primitive error types and `Task Int` Prelude wrappers.
Both return nanoseconds: monotonic values are elapsed from the runtime-local
arbitrary origin, and system values are signed from the Unix epoch. The
existing scheduler-owned `TimerClock` is the only clock authority. Real mode
uses `Instant` for monotonic time and `SystemTime` for epoch time; captured and
deterministic modes expose logical elapsed time for both, making the virtual
system clock start at the Unix epoch. Out-of-range nanosecond values saturate
at `Int` bounds instead of wrapping.
Consequences: Duration measurement and file modification timestamps share an
explicit unit, clock reads do not block or occupy the worker pool, and a
virtual sleep advances both public clocks exactly. Deterministic goldens can
exercise time without wall-clock assertions, and the VM gains no competing
clock state or error constructor. No package is added: Rust's standard
`Instant`, `SystemTime`, and `Duration` provide the required host boundary.

## #105 — 2026-08-13 — L4 — Randomness is explicit SplitMix64 state
Context: L4 requires deterministic pure draws, fresh IO seeding, fixed-seed
goldens, and a published non-cryptographic algorithm. It leaves seed
construction, signed conversion, bounded-range endpoints and bias, invalid
bounds, and deterministic-runtime behavior open. A hidden global generator
would make results depend on evaluation order, while a modulo range reduction
would bias most widths. The approved dependency list contains no randomness
crate, and host entropy would imply cryptographic properties this API does not
offer.
Decision: `StdGen` is a compiler-known opaque type represented by one immediate
`u64` SplitMix64 seed. `mkStdGen : Int -> StdGen` preserves the seed's bit
pattern and is the pure reproducibility constructor. `randomInt` advances by
the paper's fixed golden gamma, applies its Fig. 16 `mix64`, interprets all bits
as signed `Int`, and returns the next state explicitly. `randomRange` has
inclusive endpoints and uses Lemire multiply-high rejection; reversed bounds
raise an `Error` defect before consuming state. `newStdGen` is the only fresh
seeding operation: an inert action draws from one runtime-owned SplitMix
stream initialized by the scheduler's system clock. Virtual execution starts
that stream from zero.
Consequences: Pure programs replay exactly, generator use has no process-global
mutation or heap allocation, and bounded results are unbiased across the full
signed range. Rejection means callers must use the returned state rather than
assume one transition. Clock seeds can collide across runtimes and are
predictable; the API is explicitly unsuitable for cryptographic use. No
package is added because the published transition and bounded mapping are
small integer algorithms, while adding an unapproved entropy dependency would
not improve the promised semantics.

## #106 — 2026-08-13 — L5 — The capstone is a bounded, order-independent log audit
Context: L5 requires a practical program that reads many files concurrently
through a bounded channel, aggregates, writes a report, and recovers from a
missing input. Host file completions have no deterministic order. Enqueueing
all work synchronously before collecting from another bounded channel can also
deadlock when workers fill results while the producer is parked on jobs. A
golden that asserts only stdout would not prove the report was written.
Decision: `examples/log_audit` uses three `withThread`-scoped workers, separate
capacity-two job and result channels, and `concurrently` for producer and
collector. Every requested path produces one `AuditResult`; `ReadFileError`
becomes `MissingLog`, while unexpected worker errors are rethrown. The
collector combines only commutative counts and emits output after exactly five
results. The program overwrites one ignored `output/report.txt`, reads it back,
and prints it for the run golden. The tutorial uses a separate order-fulfilment
pipeline so its concurrency teaching is transferable rather than a capstone
walkthrough; that code has its own executable golden.
Consequences: Both bounded queues exert real backpressure without timing-based
synchronization, report contents are stable across host completion orders, a
missing input is an explicit tested recovery path, and reruns cannot accumulate
generated files. The capstone exercises the existing scheduler, worker pool,
typed errors, cleanup scopes, and filesystem APIs without adding a primitive,
conceptual runtime type, or dependency.

## #107 — 2026-08-13 — S1 — Strict manifests use serde, toml, and UTF-8 paths
Context: S1 needs a small package model with round-trippable manifests, strict
unknown-key handling, deterministic path-dependency graphs, and unambiguous
entry-module layout. These are serialization and host-path concerns rather
than Solveig language logic.
Decision: Add the plan-approved `serde`, `toml`, and `camino` crates to the new
`solveig-package` crate, with `camino` also used at the driver's package-path
boundary. `[package]` requires `name` and `version`, `[language]`
requires one dot-separated `entry`, and `[dependencies]` accepts only
`name = { path = "..." }`. Package roots and graph paths are canonical
`Utf8PathBuf`s; source modules are the sorted `.sv` files below `src/`.
Manifest discovery selects the nearest ancestor containing `solveig.toml`.
An explicitly supplied legacy root without a manifest still uses
`src/main.sv`, and an editor-opened bare file remains a one-module project.
Consequences: typos fail at the manifest boundary, path cycles are rejected
before source parsing, nested package roots are deterministic, and current
fixtures remain usable while examples exercise the new manifest route. Path
dependencies are represented but do not become importable until S3 threads
`PackageId` through the compiler pipeline.

## #108 — 2026-08-13 — S2 — Installed libraries live under the executable's directory
Context: S2 locks an environment override, an executable-relative library, and
an embedded fallback, but does not specify the executable-relative shape or
how embedded sources receive absolute source-map paths. Cargo installs only
the binary and cannot install arbitrary adjacent resources by itself.
Decision: `SOLVEIG_LIB` denotes the `lib` root containing `prelude/` and `std/`.
Without it, the compiler looks for `<current-exe-directory>/lib`; `just install`
copies both packages there. The final fallback uses sources embedded at build
time and registers them under the absolute build-time `lib` path. Disk-backed
environment and executable selections are canonicalized and read through the
ordinary source provider; an explicit invalid override errors rather than
silently falling through. The CLI and LSP trace both the selected root and its
origin.
Consequences: normal installations and overrides expose openable Prelude URIs,
while a copied bare binary still compiles without external files. In the bare
binary case the absolute build-time URI may no longer be openable on another
machine; compilation remains the fallback's guarantee. S3 will replace the
remaining name-based Prelude classification and dedicated cache with package
identity, without changing this location policy.

## #109 — 2026-08-13 — S3 — Package identity owns module behavior and reuse
Context: S3 requires path dependencies and Prelude to travel through one
compiler pipeline, but source imports historically named local modules without
a package prefix and Prelude behavior was inferred from hard-coded module
names. Package roots are canonicalized for graph identity, while editor
overlays and file URIs may use an equivalent caller spelling. The plan leaves
the automatic Prelude membership list and the cache's package boundary open.
Decision: A manifest package name is one valid Solveig module segment and must
be unique across the loaded graph. Every package-backed internal module name
starts with that segment; imports already beginning with a known package name
are absolute, while other imports are qualified relative to their owning
package. `PackageId` is carried by `ModuleFile`, `ModuleTable`, `ModuleApi`, and
`TypedModuleApi`. `[language].implicit` in the shipped Prelude manifest is the
only automatic-import list, and only non-implicit packages receive it. One
`PackageCache` replaces the Prelude/user split; `CachedPackage` records each
package's module identities and source hashes while invalidation still follows
the changed module's reverse-import closure. Canonical roots identify graph
packages, but the local package is rebased to the caller's equivalent spelling
so editor overlays and URIs continue to address the opened files.
Consequences: Path dependencies are importable as `package.module`, dependency
artifacts survive unrelated local edits, and duplicate first segments fail at
the manifest boundary. Prelude no longer has a name predicate or dedicated
cache and IDE default-library behavior follows `PackageKind::Implicit`.
Legacy manifest-free inputs retain their unqualified local module names for
compatibility. The shipped `std` package is deliberately not injected yet;
its explicit import surface and Prelude split belong to S4. No dependency is
added.

## #110 — 2026-08-13 — S4 — The Prelude is universal vocabulary, std is capability-owned
Context: S4 requires a small stable implicit namespace and an ordinary,
explicitly imported standard library. The old Prelude combined universal
language vocabulary with host capabilities, concurrency policy, extended list
utilities, and conversion helpers. That made every new convenience function a
potential global-name collision and gave compiler-known IO constructors a
misleading Prelude identity.
Decision: Apply one boundary test to each public name: “would every program want
this name in scope?” The Prelude retains fundamental algebraic data, `IO`/
`Task` and typed-error sequencing, defects, console basics, arithmetic,
comparison, showing, do-notation classes, and the common list traversal and
combination operations `map`, `filter`, `foldl`, `foldr`, `append`, and
`concat`. The non-automatic `std` package owns extended lists, text and bytes,
handles and files, environment and processes, channels, threads and structured
tasks, time and randomness, and networking under focused `std.*` modules.
`IOMode` and `BufferMode` now have compiler-known identities in `std.io`, and
`ProcessResult` in `std.process`; private runtime primitives remain in
`prelude.prim`. The driver injects all shipped std modules as an ordinary
`Dependency` package in both manifest and bare-file projects, while std itself
declares its Prelude path dependency.
Consequences: Existing programs must add explicit imports for moved names, but
adding another std function no longer changes every program's namespace.
Compiler and IDE pipelines load and cache std through the same package path as
other dependencies, embedded fallback remains complete, and runtime behavior
is unchanged. The split adds no Rust dependency; it is source organization,
package metadata, compiler-known identity migration, and fixture/documentation
work.

## #111 — 2026-08-17 — S5 — Package identity is the single IDE edit authority
Context: S5 requires dependency and implicit-library sources to remain fully
queryable while editor mutations refuse them. Path spelling is not a valid
authority boundary: canonical dependencies, local roots, overlays, and the
embedded fallback can all have absolute paths. The formatter itself is not
introduced until Phase T, so S5 must establish a policy it can reuse rather
than add a second, temporary formatter path.
Decision: `solveig-ide` derives edit permission only from the checked
`Project`'s `PackageKind`. `Local` files are editable; `Dependency` and
`Implicit` files return a typed, actionable `SourceEditError`; files outside
the checked project return `UnknownSource`. Rename resolves and validates its
complete declaration/reference set before returning any edit, so a single
non-local occurrence rejects the operation instead of producing a partial
workspace edit. Code actions are retained only when every edit targets a
`Local` file. LSP rename maps refusal to `RequestFailed`. Phase T formatting
must call the same `ensure_source_editable` query before producing edits. Add
the LIBRARIES-approved `thiserror` edge to `solveig-ide` for its owned error
enum.
Consequences: Hover, goto-definition, references, and completion work in every
loaded package, while editor-generated writes never cross the local-package
boundary. Users can still modify a library by opening it as the local project
or editing its source outside these IDE mutations. Formatting has a tested
permission boundary before its implementation exists and will not invent a
second read-only classification in Phase T.

## #112 — 2026-08-17 — S6 — Document compiler-library edit ownership as implemented
Context: The S6 source audit found that opening an ordinary path dependency as
the root makes it `Local`, but opening the selected shipped `prelude` or `std`
root does not. Project loading reclassifies those packages to their compiler
roles so Prelude modules do not implicitly import themselves. Therefore the
last paragraph of decision #111 is too broad if “library” includes the shipped
compiler packages.
Decision: Keep S6 documentation faithful to the current model. Manual edits to
any on-disk library remain possible, and ordinary path dependencies gain IDE
mutations when opened as the local project. Shipped Prelude/std sources remain
protected from IDE-generated edits even when opened directly. Log separation
of compiler import role from IDE edit ownership as Backlog rather than changing
the package model during a documentation task.
Consequences: Package documentation does not promise unsupported Prelude/std
refactoring. A future repair must preserve Prelude self-import avoidance while
allowing deliberate local ownership; it must not weaken S5 by simply treating
all compiler-library files as editable.

## #113 — 2026-08-17 — O1 — Criterion owns statistical benchmark sampling
Context: Phase O requires repeatable baselines across VM, language, IO, and
channel workloads. A handwritten timer would need to recreate warm-up,
sampling, outlier reporting, confidence intervals, filtering, and retained
reports, none of which is Solveig-specific. The owner approved Criterion and
asked that the full suite not run after every implementation increment.
Decision: Add Criterion 0.7 as a root development dependency and keep benchmark
code under `benches/`. The VM harness consumes public bytecode/runtime APIs; the
language harness consumes the public driver API and a normal Solveig fixture
package, so no benchmark-only production API is added. Each case validates its
complete deterministic result before sampling. Use one-second warm-up, twenty
samples, and a three-second requested measurement window. During optimization,
run only affected cases; reserve the complete suite for baseline creation,
cross-cutting changes, and the Phase O exit gate.
Consequences: O1 has statistical intervals and stored local reports without a
custom timing framework. Normal build/test work does not pay the full benchmark
runtime, IO cases leave no growing output, and later O tasks have both
interpreter-focused and user-visible warm check-to-run reference numbers.

## #114 — 2026-08-17 — O3 — Bound constrained-function specialization deterministically
Context: Post-O2 measurement found that a small user-defined `Num a` helper
called at `Int` remained 55% slower than its monomorphic control because its
free evidence binder preserved dictionary passing. O3 requires specialization
when this residue is meaningful, but also requires a size budget so many types
or large generic bodies cannot expand bytecode without limit.
Decision: Specialize only complete concrete-evidence applications of checked
functions whose core body is at most 128 expression nodes. Reuse a runtime
specialization key consisting of `DefId` plus evidence trees with erased type
arguments, because types have no runtime representation. Admit at most four
variants per function and 64 variants in one program. When any boundary is
reached, retain the existing generic dictionary call; compilation and semantics
do not fail. Specialized bodies are lowered from the original checked core with
their leading evidence binders substituted, so recursive calls reuse the same
registered clone and O2 can further lower concrete method calls.
Consequences: Small user and library abstractions recover monomorphic VM code,
while large bodies and highly polymorphic call sets have deterministic code-size
bounds. Runtime-equivalent evidence such as `Monad (IO e)` shares a clone across
erased error types. The constants are deliberately conservative and can be
retuned only with Phase O measurement; no new checker analysis or VM semantics
is introduced.

## #115 — 2026-08-17 — O4 — Patch evaluated global loads in runtime-owned code
Context: A source `LoadGlobal` must handle thunk entry, blackhole waiting,
cycles, cached failures, and already-published values. Once a particular load
site observes publication, repeating that state dispatch is pure overhead.
Bytecode programs remain reusable public artifacts, while one runtime owns all
mutable evaluation state and the moving collector must rewrite every cached
heap value.
Decision: Each runtime clones chunk instructions into a private patchable
stream. A `LoadGlobal` site that observes `GlobalSlot::Evaluated` replaces
itself with `LoadGlobalCached`; the cached opcode reads the corresponding dense
evaluated-value slot without a release-mode state branch. Publication writes
both the lifecycle slot and dense value slot. The single `Roots` traversal
visits both stores, so moving collection cannot leave the fast path with a stale
`ObjId`. Original `BytecodeProgram` instructions stay immutable and suitable
for reuse, dumps, and source-offset metadata. Runtime startup normalizes any
externally supplied `LoadGlobalCached` back to `LoadGlobal`, so only an observed
publication can create the fast opcode.
Consequences: Repeated evaluated-global loading is 4.54% faster in the focused
O4 kernel. A site is patched only after successful publication, so evaluating,
failed, cyclic, and interrupted globals keep the existing I5/J2 semantics.
Runtime startup pays one instruction-vector clone and one dense value vector;
the user-visible bytecode format and dependency graph do not change.

## #116 — 2026-08-20 — O5 — Select superinstructions from dynamic fall-through profiles
Context: Ertl and Gregg's superinstruction technique can reduce stack-machine
dispatch, but fusing guessed opcode combinations grows the interpreter and can
complicate resolved jump targets and per-instruction source maps without buying
representative performance. O5 therefore requires measurement before choosing
the fused set.
Decision: Profile one correctness-validation execution of every VM and
language benchmark, counting only dynamically consecutive bytecode offsets in
the same chunk. Retain typed shapes supported by the dominant fusible counts:
local/integer/binary (3,780,255 triples), two-local/binary (910,000 triples),
local/known-call (1,508,697 pairs), and two-local/known-call (450,008 triples).
Do not add the lower-volume generic-call, builtin-call, or tail-call variants.
Emit these instructions directly from closure-converted expression shapes
instead of rewriting an already resolved bytecode stream, preserving jump and
source-offset construction. Known-call forms run the existing safe point
before loading their local arguments, so moving collection updates the frame
roots before those values are copied to the argument stack.
Consequences: The retained forms reduce focused VM arithmetic time by 46.00%,
source arithmetic by 12.66%, and the pattern workload by 6.30%. Disabling only
known-call fusion regresses the pattern workload by 3.87%, proving that family
earns its surface independently of binary fusion. General instructions remain
available for every other expression shape, `Instr` stays within its 16-byte
guard, and the dependency graph is unchanged.

## #117 — 2026-08-20 — O6 — Inline only transient two-slot lowering collections
Context: O6 names predicate arguments, quantifiers, closure captures, and
application spines as likely small vectors, but their element and owner sizes
differ sharply. The benchmark package produced only one-element predicates;
72 of 92 non-empty quantifier lists, 561 of 604 application spines, and 36 of
42 non-empty capture sets fit in two slots. However, `Ty` is 56 bytes, making
`SmallVec<[Ty; 1]>` 72 bytes versus a 24-byte `Vec`; two inline quantifiers
take 80 bytes. Putting a two-`Rc` `SmallVec` in `CCExpr` would grow every node
from 40 to 48 bytes.
Decision: Add the already locked `smallvec` 1.15.2 package directly to
`solveig-lower`, which owns closure conversion. Use two inline slots only for
the transient application-spine and ordered capture-source work vectors. Keep
AST and persistent closure-IR fields as `Vec`, so no public representation or
recursive node grows. Correct LIBRARIES.md's stale VM ownership to the actual
`solveig-lower` owner. A four-slot trial must not be retained without beating
the smaller form.
Consequences: The representative closure conversion avoids 597 heap
allocations without changing retained IR sizes. Cold check-to-run time falls
4.62%, from a 69.533 ms to a 66.321 ms estimate. Four slots show no significant
improvement and a 1.26% worse point estimate, so two remains the measured
capacity. The package graph gains one direct edge but no new resolved crate,
because `smallvec` was already locked transitively by the LSP stack.

## #118 — 2026-08-20 — Owner request — Explicit instance method equation groups
Context: After completing Phase O, the owner chose instance method equation
groups before formatter work and explicitly deferred instance-local method
signatures. Decision #76 established the semantics and implementation path for
top-level equations but left class and instance bodies out of that step.
Decision: Explicit methods inside an `instance` may use adjacent repeated
equations with pattern parameters. They obey the same source-order,
nonzero-arity-on-repeat, and equal-arity rules as top-level equations. Syntax
lowers method parameters to the existing `SurfacePattern`; resolution uses the
shared equation grouping validator and the same `TermExpr::Match` construction;
checking, exhaustiveness/redundancy analysis, lowering, runtime behavior, and
editor pattern facts reuse their existing paths. Instance-local signatures and
equation groups for class default bodies remain deferred.
Consequences: One instance contributes one checked method and one runtime
dictionary entry per method name regardless of equation count. Pattern
constructors, binders, wildcards, and equation bodies retain precise IDE facts.
No new core form, checker algorithm, VM behavior, dependency, or registered
production type is introduced. A non-exhaustive instance method continues to
use the existing `TC0015` instance-method diagnostic wrapper, with the complete
multi-column coverage explanation as its cause.

## #119 — 2026-08-20 — Owner request — Phase U precedes the deferred formatter
Context: Phase O and explicit instance method equation groups are complete.
The owner chose to establish a coherent operator/Prelude contract and a
practical standard library before returning to formatting. A mixfix design was
considered and explicitly dropped from current scope. The existing Prelude and
std packages already provide the package/runtime foundation, so this is a
library-contract and depth phase rather than a second package-system phase.
Decision: Defer all Phase T tasks without cancelling them and add Phase U with
five outcome tasks: core operators and Prelude; std foundations and
collections; parsing and JSON; HTTP and HTTPS; integrated acceptance and the
phase gate. U1 is one deliberate breaking migration with no parallel legacy
Prelude. Ordinary operators remain library terms; expression `(::)` becomes a
first-class term backed by canonical `Cons`; prefix negative syntax continues
to resolve to `negate`. Add `PartialOrd`, remove `Ord Float`, and expose an
explicit total Float comparison. When Prelude and std instances benefit from
pattern matching, write them as instance method equation groups; primitive
forwarders and naturally single equations stay direct.
Consequences: U1 is the first active task and Phase T resumes after U5. The
five progress entries stay outcome-sized while PHASE_U_CORE_LIBRARIES.md owns
their detailed acceptance criteria. The phase adds no mixfix syntax, lazy
operators, overloaded numeric literals, hash collections, registry package
manager, or formatter implementation.

## #120 — 2026-08-20 — Phase U1 — Instance ownership follows package identity
Context: U1 splits the implicit Prelude into focused modules, including a
dedicated `prelude.instances`. The existing orphan check compared module ids,
which classified every coherent Prelude instance as an orphan even though the
class, types, and instances belong to one package. Solveig now has stable
`PackageId` ownership from Phase S.
Decision: Resolve orphan status once, while module-to-package ownership is
available. An instance is non-orphan when its defining package owns either the
class or the outer type constructor. Preserve the warning when neither package
matches, and carry the resolved boolean through checked instance data.
Consequences: Packages can organize lawful instances into focused modules
without warning noise. Unrelated user packages still receive `TC0018`; the
warning golden now uses `Semigroup Int` from the user package to prove that
boundary. Instance selection, overlap detection, and global visibility are
unchanged.

## #121 — 2026-08-20 — Phase U2 — Retain measured persistent collection representations
Context: U2 requires practical immutable Vector, ordered Map/Set, and Queue
without disguising ordinary lists behind unsupported complexity claims. The VM
has no native immutable array value, and adding one before measuring the
language-level alternatives would enlarge the heap, collector, builtin, and
compiler-known type surface speculatively.
Decision: Implement Vector as a persistent AVL sequence tree with cached height
and size, Map as a persistent AVL search tree with cached height and size, Set
as the lawful unit-valued Map specialization, and Queue as Okasaki's two-list
FIFO. State the actual bounds in public docs. Retain focused Criterion controls
for tree Vector versus list indexing, AVL Map versus association-list lookup,
and two-list Queue versus append-list FIFO. Add no Rust dependency or VM type.
Consequences: On the Phase O baseline machine the selected cases measured
4.02x, 2.94x, and 2.49x faster than their list controls respectively. Vector
index/update/snoc and Map/Set lookup/update are logarithmic; Vector and ordered
collection traversal are linear; Queue ends are amortized constant time. A
future native wide-branch Vector may reduce constants behind the same safe API,
but U2 does not acquire new GC surface without evidence that it is needed.

## #122 — 2026-08-20 — Phase U2 — Whole-file limits are enforced while reading
Context: The convenient `readFile` and `readFileBytes` operations are strict
and previously offered no library allocation bound. Checking `getFileSize`
before reading would not make them safe because a file can grow between the
metadata query and the read. Incremental handles are appropriate for streams,
but callers with a naturally bounded whole input still need a concise API.
Decision: Keep the existing unrestricted readers for trusted small inputs and
add `readFileLimited path maximumBytes` plus `readFileBytesLimited path
maximumBytes`. The blocking worker opens the file and reads at most one byte
beyond the non-negative limit, using that byte only to detect overflow. Text
limits count UTF-8 bytes. Invalid and exceeded limits use the existing
`ReadFileError path message` vocabulary. Also make list `take` and `drop`
interpret every non-positive count consistently as zero.
Consequences: Bounded whole-file callers have a race-free runtime-enforced
allocation contract without a second error hierarchy or a new dependency.
The unrestricted API remains source-compatible and explicitly documented as
unbounded. Streaming callers still use scoped handles and bounded chunks.

## #123 — 2026-08-20 — Phase U2 — Captured children remain worker-owned until reap
Context: `runProcess` used `Command::output`, so both captured streams could
grow without a library bound. Interrupting its Solveig owner only tombstoned
the request: the blocking worker retained an unkillable-from-the-scheduler
`Child`, and runtime shutdown could wait indefinitely for it. Moving `Child`
into scheduler state would cross the VM/host ownership boundary, while reading
stdout and stderr sequentially can deadlock when the other pipe fills.
Decision: Keep `runProcess` as the explicit unrestricted convenience and add
`runProcessLimited program arguments maximumPerStream`. The limit counts bytes
separately for stdout and stderr; invalid limits fail before spawn, and either
overflow terminates and reaps the child before raising the existing
`RunProcessError`. A blocking worker retains sole `Child` ownership while two
scoped pipe readers drain stdout and stderr concurrently. Each process request
has a scheduler-held cancellation sender; interruption and `IoSubsystem` drop
signal the worker, which polls at one millisecond, terminates the direct child,
reaps it, and only then posts the discardable completion.
Consequences: Active process count remains bounded by the existing worker
pool, child handles never enter VM state, and cancelled direct children do not
survive their Solveig task or delay normal worker reuse. At most the configured
bytes per stream are retained, plus fixed reader buffers. Descendants created
by the child are explicitly outside the direct-child ownership contract. No
dependency or new public error constructor is added; the private
`ProcessSignal` boundary is registered in TYPE_REGISTRY.

## #124 — 2026-08-20 — Phase U2 — Invalid public bounds remain ordinary data or typed errors
Context: The final U2 audit found three public precondition leaks. `std.list`
encoded inclusive versus exclusive range behavior as a Boolean flag;
`std.random.randomRange` raised an untyped defect for reversed caller bounds;
and `std.channel.newBoundedChan` raised a defect for an invalid capacity even
though other fallible IO resource construction uses `IOError`. TCP resources
also exposed only manual close operations despite the established bracketed
handle API.
Decision: Make `range start end` half-open and add the explicit
`rangeInclusive start end`; both return empty for descending bounds and avoid
subtracting past `Int` minimum. Make `randomRange` return `Maybe (Pair Int
StdGen)`, with `Nothing` for reversed inclusive bounds. Add
`InvalidChannelCapacity Int` to `IOError`; the std wrapper validates the full
supported `1..u32::MAX` range before constructing the internal primitive
action. Add `withConnection`, `withListener`, and `withAcceptedConnection` as
bracketed TCP ownership scopes, plus `closeListener` for the raw listen result.
Consequences: Invalid data supplied to the public std surface no longer needs
`catchDefect`; valid random draws retain the same SplitMix transition and valid
bounded channels retain the same runtime representation. Existing explicit
file, handle, socket, process, channel-close, and cancellation error behavior
is unchanged. The migration is deliberately breaking inside U2 and leaves no
Boolean-range or defect-based compatibility API beside the final contract.

## #125 — 2026-08-20 — Owner request — U3 exposes a generic parser-combinator library
Context: U3 already required a parser library before JSON. The owner clarified
that this must be a reusable generic parser-combinator library in std, not a
JSON-shaped parser utility or an interface to Solveig's compiler parser.
Decision: U3 adds public `std.parser` parser values generic in their result,
with sequencing, choice, repetition, optionality, labeling, recursive grammar
support, structured positioned errors, explicit complete-input entry points,
and predictable consumed-input/backtracking semantics. Text and byte entry
points share one combinator engine. JSON parsing and typed decoding are clients
of this library.
Consequences: U3 begins with the reusable parser abstraction and proves it on
at least one non-JSON grammar before JSON. The implementation follows the
Hutton–Meijer and Parsec references now recorded in THEORY, adds no compiler
parser dependency, and does not duplicate the compiler's CST parser.

## #126 — 2026-08-20 — Owner request — U3 parser input and custom errors are generic
Context: A result-generic text/byte parser would still force user token streams,
incremental sources, and binary formats through library-owned input types. The
language deliberately has neither multi-parameter typeclasses nor type
families, so it cannot associate an arbitrary input type with its token type in
the Haskell `Stream` style. Making the complete error arbitrary would also make
choice, labels, context, and furthest-position merging depend on a user-supplied
and potentially incoherent error algebra.
Decision: Collapse the parser engine and non-JSON proof grammar into U3.1, with
JSON as U3.2. Use `Parser input customError value` plus the ordinary value
`InputOps input token`. Input operations own advancement, position,
checkpoint restoration, and token descriptions. The library owns structured
`ParseError customError`; custom values extend it and callers may map the final
error at the boundary. Partial inputs return resumable need-more results and
receive chunks from outside the pure parser. Complete persistent inputs restore
their retained checkpoint directly; feedable inputs retain enough source to
restore against the newest supplied chunk. Static combinators are preferred,
while monadic bind remains available as a dynamic boundary.
Consequences: Lists, text, bytes, pre-tokenized grammars, and user-defined
checkpointable streams share one parser algebra without new syntax, language
features, compiler-parser dependencies, or IO in parsing. Destructive sources
must buffer the portion still reachable by backtracking; commitment permits a
stream adapter to release older input. Public parser doc comments are acceptance
surface rather than optional prose, and U3.1 includes a non-JSON grammar that
exercises both complete and incrementally supplied input.

## #127 — 2026-08-20 — Owner request — Parser ergonomics use universal classes without a false Alternative
Context: The first U3.1 acceptance grammar mostly used named parser
combinators even though Solveig now supports typeclass-driven operators,
sections, point-free definitions, and generic do notation. The owner requested
that the parser use those language capabilities and authorized a general
Prelude class such as `Alternative` if one was semantically required.
Decision: Keep the existing lawful `Functor`, `Applicative`, and `Monad`
instances for `Parser input customError` and exercise their universal `<$>`,
`<*>`, `<*`, `*>`, `>>=`, and do-notation paths. Add the std-owned Haskell-style
`parser <?> expectedName` operator as the documented infix alias of `label`,
with precedence zero. Do not add `Alternative`: correct choice over a feedable
input requires the external `InputOps input token` value to restore an old
checkpoint against newly supplied chunks, while a single-parameter
`Alternative (Parser input customError)` instance has no coherent way to
recover that value. Keep `choice ops left right` explicit.
Consequences: Static grammar structure reads applicatively, genuinely dynamic
grammar structure may use do/bind, imported custom fixity and operator sections
are acceptance-tested, and parser choice remains correct across stream
boundaries. Prelude gains no class that its motivating parser cannot implement.
A future associated input/token mechanism or a deliberate parser
representation redesign may reopen `Alternative`; U3 does not fake it through
global state, duplicated input operations, or an awkward operator operand.

## #128 — 2026-08-20 — Phase U3.2 — Exact bounded JSON over general bulk byte primitives
Context: JSON needs byte-level UTF-8 correctness and useful performance, but a
grammar implemented through `bytesIndex : Bytes -> Int -> Maybe Int` would
cross the VM boundary and allocate `Maybe` for every scanned byte. Putting JSON
itself in the VM would make a reusable std format into runtime policy. JSON
numbers also exceed `Int` and cannot be rounded through `Float` without losing
input information or obstructing a future `BigInt`.
Decision: Keep all JSON grammar, duplicate-name policy, limits, values,
rendering, and decoding in `std.json`. Add only general allocation-free byte
span/find primitives, direct UTF-8 slice decoding, and Unicode scalar
conversion at the compiler/VM boundary. Represent JSON numbers as validated
exact decimal spellings behind `JsonNumber`; retain `Vector` arrays and ordered
`Map` objects; reject duplicate names; and apply explicit total-input, depth,
string-token, container-item, and number-token bounds. Direct `Decoder` values
construct primitive, homogeneous-array, and homogeneous-object results on the
shared `std.parser` semantics without first allocating a `Json` tree.
Consequences: The hot path scans whitespace, digit runs, and ordinary string
spans in Rust without per-byte language allocation, while JSON remains an
ordinary documented std module. Rendering is deterministic and revalidates
even directly forged number values. `JsonNumber` can gain a `BigInt`
constructor later without changing the `JsonNumberValue` case. The focused
U3.2 benchmark compares the bulk digit boundary with scalar byte lookup; the
complete suite remains deferred to U5 as required by the owner benchmark
policy.

## #129 — 2026-08-20 — Phase U4 — Blocking HTTP uses ureq with verified platform TLS
Context: U4 requires correct HTTP/1.1 framing and verified HTTPS. Building an
HTTP parser, connection pool, redirect engine, certificate verifier, and TLS
stack inside the VM would duplicate security-sensitive infrastructure. The VM
already keeps blocking host work off the green-thread scheduler, while adding
an async client would also add a second scheduler and a substantially larger
runtime dependency surface.
Decision: With explicit owner approval, add `ureq` 3.4 to `solveig-vm` with
default features disabled and only `rustls` plus `platform-verifier` enabled.
Configure redirects, timeout, response-header bounds, and response-body bounds
at the host boundary. HTTP status codes, including 4xx and 5xx, remain ordinary
responses; transport, TLS, timeout, redirect, and bound failures become typed
`IOError` constructors. Solveig interruption tombstones the request promptly;
the blocking worker owns and drops the host response no later than its
configured timeout.
Consequences: HTTPS uses the operating system's certificate-verification policy
through rustls-platform-verifier, HTTP content-length and chunk framing use a
maintained implementation, and the VM gains neither Tokio nor a second event
loop. At most four host HTTP calls run at once through the existing worker
pool. Cancellation immediately releases the Solveig process but cannot abort a
blocking ureq call mid-system-call, so worker reclamation is timeout-bounded
rather than instantaneous.

## #130 — 2026-08-21 — Phase U5 — Application configuration and HTTP convenience stay in std
Context: Practical network applications need process-environment configuration,
optional dotenv files, and a concise request path. Reimplementing those policies
inside Release Radar would make the example larger than the behavior it
demonstrates, while adding GitHub-specific authentication or dotenv evaluation
to the VM would turn host mechanisms into application policy.
Decision: Keep the VM boundary unchanged. `std.env` owns bounded strict dotenv
parsing and loading: no interpolation, command evaluation, or retained secret
source text; existing process variables win. `std.http` adds `fetch`,
`fetchWith`, `send`, and request modifiers above the existing bounded request
API while preserving typed failures and ordinary 4xx/5xx responses. The small
`std.testing` surface consists only of pure labeled `Result` assertions, with no
global registry or second runner. Release Radar owns GitHub headers, token use,
quota/status interpretation, ETag cache merging, and completion-order display.
Consequences: Ordinary applications get a short safe path without losing the
low-level request API. A checked-in `.env.example` documents configuration while
the real `.env` and fixed cache file remain ignored. Automated coverage targets
the reusable std APIs and a hermetic loopback acceptance package; Release Radar
is run or measured explicitly and is never a network-dependent test fixture.

## #131 — 2026-08-21 — Owner request — Bounded tuples are syntax over Prelude products
Context: Solveig exposed only the named `Pair`/`MkPair` product, which made
ordinary APIs noisy and prevented products of other arities. The owner requested
uniform tuple expressions, types, patterns, and constructors through arity eight,
complete removal of the old pair surface, and precise nested hover behavior.
Decision: Add source tuples for arities two through eight. `()` remains Unit and
there is no one-tuple. Tuple syntax lowers to Prelude-owned `Tuple2`…`Tuple8`
ADTs and their internal constructors; all user-facing type, constructor,
exhaustiveness, runtime-display, and IDE rendering uses `(a, b, …)` and `(,)`…
`(,,,,,,,)`. Tuple constructors are ordinary first-class constructors. Tuple
patterns accept full pattern elements directly, so `(Atom a, Atom b)` needs no
extra grouping and works identically in case arms, top-level equation groups,
and instance method equation groups. Arity overflow and omitted fields are
source diagnostics.
Consequences: Prelude and std APIs, examples, documentation, fixtures, and
bench programs use tuple syntax exclusively; `Pair` and `MkPair` disappear from
the active language surface. Nested tuple delimiter hover resolves the complete
tuple type while each element resolves its own type. The fixed bound keeps the
Prelude instance and runtime representation surface explicit; raising it later
requires adding the corresponding Prelude product and instances rather than a
silent parser-only extension.

## #132 — 2026-08-21 — Owner request — Local patterns are strict and exhaustive-only
Context: Expression lets, do lets, monadic binds, and lambdas accepted only
identifier/wildcard binders even though function equations and case arms shared
a complete nested pattern grammar. Adding refutable local patterns would
otherwise require either a new runtime match-failure channel or implicit monad-
specific failure behavior.
Decision: Accept the existing pattern grammar in all four local binder
positions, including nested constructors, tuples, lists, literals, and
wildcards. Require every local pattern to be exhaustive for its inferred type
using the existing coverage checker. Evaluate each strict scrutinee or lambda
argument exactly once and lower rich binders through the existing typed `case`
machinery. Parentheses group a constructor or tuple pattern into one lambda
parameter, and `(pattern : Type)` annotates the whole parameter pattern.
Consequences: `fun _ => ()` ignores one argument and `fun (User name email) =>
email` destructures one single-constructor value. Tuple and single-constructor
patterns are ordinarily exhaustive; `fun (Just value) => value`, fixed-length
list patterns, and literal binders are rejected unless the inferred type proves
them exhaustive. Users write `case` when alternatives need different behavior.
No defect, typed IO error, `MonadFail` analogue, VM instruction, or runtime
representation is introduced, and old identifier/wildcard source remains
compatible.

## #133 — 2026-08-21 — Owner request — Public documentation is user-centered and executable
Context: The root README and monolithic tutorial mixed language teaching with
phase history, repository fixtures, example-application commentary, and an
installation shortcut requiring an extra task runner. Long practical chapters
could also claim working code without an independent documentation-owned
acceptance surface. Explicit limited file reads in simple examples made a
library policy look like mandatory user ceremony.
Decision: Make `docs/tutorial/` a chaptered first-time-user course and keep
development chronology out of it. Use `readFile` and `fetch` as the ordinary
ergonomic paths; teach limited file reads, custom HTTP limits, and JSON bounds
only where input trust or resource policy makes them meaningful. Keep complete
tutorial programs under `docs/tutorial/code/`, separate from showcase
applications, and execute copied hermetic instances in an integration test.
Install with Cargo commands directly and document the optional library-source
copy without requiring `just`.
Consequences: README and tutorial claims are checked against the compiler,
Prelude, std, CLI, and editor surface rather than project plans. Basic language,
file IO, bounded concurrency, and loopback HTTP examples fail the normal test
suite if their APIs or outputs drift. Contributor-only VM and benchmark records
may retain implementation history, but newcomer navigation does not depend on
them. Explicit limits remain available without burdening ordinary file and HTTP
call sites.

## #134 — 2026-08-24 — Owner request — Correctness and endurance tests have separate gates
Context: The default workspace suite serialized 26 root integration binaries,
ran 98 runtime fixtures inside one test, and repeated a complete retained-LSP
check 1,000 times on every change. On the current workspace the ordinary gate
took roughly seven minutes even after warm compilation, while the LSP endurance
case alone took about 350 seconds. This obscured failures and made unrelated
library work pay for stress rather than correctness coverage.
Decision: Keep every root integration test but register the files as modules of
one explicit `integration` test target, allowing libtest to schedule independent
tests together. Split runtime goldens, diagnostic goldens, LSP diagnostic
conversion, and exhaustive editor token sweeps into four deterministic shards;
four bounds concurrent compiler instances without a custom pool or dependency.
Keep the retained-state assertions in a ten-edit default regression and preserve
the exact 1,000-edit scenario as an explicitly ignored endurance test required
after changes to retained LSP state, snapshots, or cache ownership.
Consequences: `cargo test --workspace` remains the complete default correctness
gate and still executes all 121 root integration tests. Focused root suites now
use module filters on `cargo test --test integration` rather than separate Cargo
test-target names. The full endurance command is recorded in STARTER_PROMPT.md.
No fixture, assertion, snapshot, production behavior, compiler cache, runtime
parallelism, or dependency changed.

## #135 — 2026-08-24 — Phase T1 — Formatter documents use `pretty` 0.12.5
Context: Phase T requires width-sensitive grouping and fitting, while hand-rolled
lookahead would duplicate a subtle general pretty-printing algorithm and violate
the approved-library policy.
Decision: Add `pretty` 0.12.5 to the new `solveig-fmt` crate and construct boxed
Wadler/Lindig documents directly from the lossless CST. The formatter's only
production dependency edge besides `pretty` is downward to `solveig-syntax`.
Consequences: Solveig owns language-specific document construction and style,
while the maintained crate owns fitting and strict rendering. No formatter
logic enters the parser, driver, compiler pipeline, or VM.

## #136 — 2026-08-24 — Phase T3 — `proptest` drives generated formatter verification
Context: T3 requires the formatter to preserve syntax, comments, idempotence,
and width beyond a fixed repository corpus. Hand-written examples cannot
economically exercise recursive combinations of otherwise valid constructs.
Decision: Add the plan-approved `proptest` 1.11.0 as a workspace test dependency
used only by `solveig-fmt`. Generate 256 bounded recursive valid programs and
run the same parse, normalized-surface-AST, comment, idempotence, and width
checks used for every file in the fixed repository corpus.
Consequences: Counterexamples shrink to small reproducible programs while the
production formatter retains only its existing `solveig-syntax` and `pretty`
dependency edges. The dependency affects test builds and the lockfile only; it
does not enter the compiler, CLI, parser, or runtime.

## #137 — 2026-08-24 — Phase T4 — The CLI validates complete format selections before writing
Context: The formatter crate is deliberately a pure CST transformation, while
the user-facing command must read paths, render parse diagnostics and diffs,
apply edits, and obey decision #111's existing `PackageKind` authority. Putting
filesystem policy in `solveig-fmt` or reclassifying paths in the CLI would
either destroy that purity or create a second read-only policy.
Decision: Compose the existing lower crates at the root `solveig` boundary:
`solveig-base` and `solveig-syntax` parse each selected source,
`solveig-fmt` formats its CST, `solveig-report` renders parse diagnostics,
`solveig-ide` supplies `ensure_source_editable`, and `solveig-package` locates
the nearest package root and identifies its local modules. Canonicalize explicit
paths before the shared editability query. Validate permissions and parse every
selected file before applying any write. Standard input never invokes package
editability because it cannot mutate a project source.
Consequences: `solveig fmt` supports local packages, explicit directories,
standalone files, CI check mode, stdin, and configurable width without adding a
second parser, formatter, or package classifier. A parse or permission failure
leaves the entire selected set unchanged. The root manifest gains only existing
workspace-crate edges; no third-party dependency or lower-layer upward edge is
introduced.

## #138 — 2026-08-24 — Phase T5 — IDE formatting selects one retained CST definition
Context: LSP formatting must use unsaved overlays, preserve the formatter's
single CST-to-text implementation, obey package read-only policy, and avoid
pretending that arbitrary token ranges are safe in a layout-sensitive language.
Reparsing inside the protocol adapter, constructing an LSP-specific formatter,
or deriving package ownership again would each create a second authority.
Decision: Let `solveig-ide` depend downward on the pure `solveig-fmt` crate and
return the existing `SourceTextEdit` payloads from snapshot formatting queries.
Whole-document formatting calls `solveig_fmt::format`. Range formatting uses
the retained `PositionIndex` top-level `CstId`s and proceeds only when the
request intersects exactly one definition, then calls the formatter's subtree
renderer and replaces that subtree's concrete owned source range. Both queries
invoke the existing `ensure_source_editable` authority first and return no edit
for parser-error CSTs. `solveig-lsp` only converts protocol positions/edits and
reads the optional positive `lineWidth` formatting property, defaulting to 100.
Consequences: Formatting sees the same overlay snapshot as every other editor
feature, cleanly refuses dependency and implicit sources, cannot partially
rewrite cross-definition ranges, and adds no protocol knowledge to the IDE or
project knowledge to the formatter. `onTypeFormatting` remains out of scope.
The only new dependency edge is between existing workspace crates; no external
library, formatter implementation, source edit type, or position lookup path is
introduced.

## #139 — 2026-08-24 — Phase T6 — VS Code initializes formatter width and uses standard editor actions
Context: The VS Code language client routes the server's advertised document
and range formatters automatically, but its standard formatting request carries
editor indentation fields rather than Solveig's custom `lineWidth` property.
Adding client middleware or a save listener would duplicate standard LSP and
editor behavior merely to transport one stable formatter default.
Decision: Expose `solveig.formatting.lineWidth` as an extension setting and send
it once in `initializationOptions.formatting.lineWidth`; restart the language
server when it changes. Retain that positive value as the server default while
allowing a positive request-local `FormattingOptions.lineWidth` to override it
for other clients. Implement `Solveig: Format Document` by invoking VS Code's
built-in `editor.action.formatDocument`, and leave format-on-save entirely to
the language-scoped `editor.formatOnSave` setting.
Consequences: Explicit formatting, selection formatting, and format-on-save all
use the one LSP provider and the one `solveig-fmt` renderer. VS Code users get
the sole style option without custom request middleware, while other LSP
clients can configure initialization defaults or individual requests. A width
change restarts the server rather than introducing dynamic configuration state,
and no JavaScript formatter, save hook, external package, or new protocol method
is added.

## #140 — 2026-08-24 — Owner request — Modules default to package-internal visibility
Context: Phase S gave every source a stable package identity, but every
top-level binding still leaked through its module API. Declaration-level
`private`/`public` modifiers would visually fragment otherwise aligned
functional definitions, while Haskell's omitted export list would preserve the
accidental export-all behavior. The owner approved a centralized module design
with package-internal defaults and asked to implement it before deepening std.
Decision: A declaration is visible throughout its package by default. One
optional `export (...)` directive publishes selected names externally and one
optional `private (...)` directive restricts exceptional names to the defining
module. `T` exports/imports an opaque data type and `T(..)` opens every
constructor; partial constructor lists are absent. Classes are indivisible with
their methods, required superclasses, defaults, and fixities. `import M` is
qualified-only; `as` changes the qualifier; selected lists additionally bring
names unqualified; `(*)` explicitly opens all; individual selections may be
renamed; there is no `hiding` or import-order winner. `reexport M(spec)` creates
a qualified dependency and republishes the selected permissible API without
opening it locally. Module names remain path-derived and declarations carry no
visibility modifier.
Consequences: The resolver retains a module's complete API separately from its
external projection, so sibling compilation and IDE navigation do not lose
private implementation facts. Prelude/std must explicitly publish their user
surface and representation helpers stop leaking into snapshots. This is a
deliberate breaking migration with no legacy export-all/import-all mode. Syntax
stays in `solveig-syntax`; all visibility, ambiguity, opacity, re-export, and
import policy stays in `solveig-resolve`.

## #141 — 2026-08-24 — Owner request — Phase V uses one total strict library foundation
Context: Phase U proved collections, generic parsing, exact JSON, verified
HTTPS, concurrency, and broad host IO, but the public layer remains uneven:
partial or stack-sensitive finite-list operations, operation-shaped `IOError`
constructors, repeated error renderers, shallow collection APIs, verbose parser
adapters, whole-body HTTP, and bare strings/integers for several domains. The
owner approved an end-to-end redesign aimed at a practical and performant
"Haskell, but better" rather than isolated additions.
Decision: Add Phase V as four outcome tasks: module boundaries; total strict
foundations; practical effects/codecs/networking; and complete migration/gates.
Canonical safe operations return `Maybe`/`Result`; defects require explicit
`expect`. Use typed domain errors over a stable host-error boundary, opaque
domain types, packed `String`/`Bytes` with builders, stack-safe finite
collections, and persistent hash collections governed by `Eq`/`Hash`
coherence. Use one pull-based `Stream scope e a` for every incremental source;
rank-2 scope callbacks prevent resource escape. Keep concise trusted whole-input
operations, explicit bounded policy variants, and scoped streaming for large or
indefinite inputs. Structured concurrency remains explicit and generic over
worker errors. High-level policy stays in Solveig; Rust owns only host mechanisms
and measured packed-data primitives.
Consequences: Filesystem, process, parser, JSON, HTTP/TLS, DNS/TCP/UDP, time,
randomness, testing, text, and collections converge on one error/resource/data
vocabulary instead of parallel subsystem APIs. Prelude remains small and
law-driven; std becomes broad and explicit. The phase adds no laziness,
async/await, effect handlers, `MonadFail`, `MonadIO`, `Ord Float`, numeric
defaulting, or speculative fast API. Benchmarks remain selective until the
phase exit, and live services remain outside correctness tests.

## #142 — 2026-08-25 — Phase V1 — Graph coherence precedes constrained term checking
Context: Instances are properties of the complete loaded package graph, but the
old single-module frontend made their availability depend on which imported
modules had already been checked. The checker also diagnosed overlap and
reported orphans from that incomplete import-shaped environment. A reusable
checked module therefore could not remain valid when an otherwise unrelated
module began or ceased contributing an instance.
Decision: Stage the frontend as resolve every module, validate the complete
resolved instance graph in `solveig-resolve`, then check terms against one fixed
graph-wide instance environment. Resolver diagnostics `RES0021` and `RES0022`
make alias-expanded orphan ownership and structural head overlap hard errors
before any constrained term is checked. Global supporting type/class identities
enter checker environments without entering name lookup, so this does not
simulate instances with imports or leak hidden names. Retain the set of modules
that contain instances in `PackageCache`; when normal dependency invalidation
reaches a current or former contributor, invalidate every module in the loaded
graph.
Consequences: Instance availability and failure are independent of module order
and use sites, and instances remain absent from import/export syntax. The
resolver owns coherence, the driver only orchestrates the three stages, and the
checker retains only directional instance matching and evidence construction.
Ordinary edits keep normal incremental reuse; an instance-graph change
deliberately rechecks the graph because every constrained module semantically
depends on the fixed candidate set. No dependency or synthetic import is added.

## #143 — 2026-08-25 — Owner request — Module headers preserve flexible source order
Context: V1 centralized module visibility but prescribed visibility directives,
re-exports, then imports as one rigid order. That made an imports-first module
impossible even though export/private/re-export semantics are module-wide and
independent of source order. Declaration-level modifiers remain undesirable,
but centralization does not require one aesthetic header order.
Decision: The initial module header accepts `import`, `export`, `private`, and
`reexport` in any order and retains their source order in the lossless CST. The
formatter normalizes each item and the boundary before declarations without
reordering header items. The first ordinary declaration closes the header;
later header items are errors rather than lexical visibility or import scopes.
The surface AST continues to aggregate imports and visibility categories for
the existing resolver model.
Consequences: Users may place exports after imports or interleave header groups
without changing module semantics, while every module still has one visually
bounded, statically understandable header. Existing directive-first source
remains valid. The change is the owner-added entry correction to V2 and affects
syntax, formatting, tests, and documentation only; it adds no declaration
modifier, resolver policy, dependency, or new retained type.

## #144 — 2026-08-25 — Owner request — Prelude follows Haskell vocabulary
Context: The initial V2 plan proposed a second rendering class named `Display`
and retained the Rust-shaped `Result`/`Ok`/`Err` sum alongside the already
established `Either`/`Left`/`Right`. That would make two pairs of abstractions
with indistinguishable roles and force users to translate between them.
Decision: Keep `Show` as the sole general rendering class and require useful,
deterministic `Show` instances for public errors. Use `Either e a` with `Left`
for failure and `Right` for success as the sole fail-fast pure error value.
Remove the duplicate `Result` vocabulary during V2. New general-purpose class
and function names follow Haskell conventions where those conventions are
clear; in particular the hashing class is `Hashable` with `hashWithSalt`, not
`Hash`. Accumulating errors remain an explicit, semantically different
`Validation` type.
Consequences: Prelude and std have one rendering vocabulary and one pure typed
failure sum. Existing Solveig sources using `Result`, `Ok`, or `Err` require a
mechanical migration, while Rust implementation code continues to use Rust's
unrelated host `Result`. No compatibility alias survives to make the obsolete
names look canonical.

## #145 — 2026-08-25 — V2 — Strict lawful container algebra is explicit
Context: Solveig already had `Functor`, `Applicative`, and `Monad`, but generic
finite-container code still depended on List-specific folds and sequencing.
Adding the Haskell algebra without stating strictness, effect order, hashing
coherence, or the supported instance set would import ambiguity that does not
fit a strict practical language.
Decision: Add `Foldable`, `Traversable`, and `Hashable` with Haskell-style names.
`Traversable` requires both `Functor` and `Foldable`; `sequenceA` is defined by
`traverse`. There is one strict `foldl`, not a lazy/strict pair, and List's
`foldl`, `foldr`, and `traverse` are stack-safe for user-sized finite input.
Traversal preserves shape and visits effects sequentially from left to right,
including for `IO`; concurrency remains explicit. Lawful instances cover
`Maybe`, strict `List`, `Either` in its right parameter, and tuples of arity
two through eight in their final parameter. `Hashable` requires `Eq`, exposes
`hashWithSalt` plus `hash`, and requires equal values to hash equally. Its
deterministic polynomial mixing is suitable for hash collections, not stable
serialization or cryptographic use. Provide structural instances for exact
primitive and algebraic values, but no `Hashable Float` because the language
has no accepted equality/hash policy for floating-point edge cases.
Consequences: Existing `foldl`/`foldr`, `mapM`, and `sequence` call sites remain
source-compatible while becoming generic over lawful containers. Tuple and
sum/product structure compose without bespoke user loops. Exact hash values
remain an implementation detail, so a future `BigInt` instance can be added
without freezing `Int` representation or a wire format. Tests execute the
identity, composition, naturality, order, stack-safety, and equality/hash
contracts rather than relying only on type snapshots.

## #146 — 2026-08-25 — V2 — Host failures use stable causes and domain context
Context: The closed `IOError` grew one constructor per primitive, mixed host
failures with UTF-8 decoding and validation policy, forced exhaustive
application renderers to change whenever std gained an operation, and erased
worker error types in bounded concurrency. Renaming those constructors would
retain the same scaling defect.
Decision: Replace it with `HostError HostErrorKind String String`: one stable,
cross-platform cause category plus operation and diagnostic host message.
`Task a` becomes `IO HostError a`; primitive and handle-oriented `std.io`
remain the low-level host boundary. Higher-level modules own `FsError`,
`ProcessError`, `NetError`, `HttpError`, and `EnvError`, preserve useful domain
context, and may wrap the original host cause. Strict decoding uses the pure
`Utf8Error` with a zero-based invalid byte offset. Every public error has lawful
`Eq` and useful `Show`; control flow matches stable structure rather than host
message text. `mapConcurrentlyBounded` is generic over worker error `e` and
returns `ConcurrentError e`, distinguishing pool infrastructure from worker
failure; `concurrentHostError` is the explicit convenience collapse for Task
workers.
Consequences: Adding a primitive no longer expands a public operation sum.
Existing exhaustive `IOError` matches migrate to stable kinds, operation
accessors, or domain wrappers. Host wording can vary without changing the
portable decision vocabulary. Domain APIs stay precise, generic workers retain
their error values, and no errno, platform enum, row type, compatibility alias,
or second concurrency implementation enters the language.

## #147 — 2026-08-25 — V2 — Outside-world values carry units and invariants
Context: Filesystem, timer, network, process, and HTTP APIs still accepted
interchangeable strings and integers after their errors became domain-specific.
That allowed invalid ports and paths to reach host work, confused monotonic
readings with wall-clock epochs, made process calls positional, and exposed
HTTP response constructors that bypassed validation.
Decision: Put every strong value in its owning std module while retaining raw
Prelude primitives solely as the VM boundary. `std.path` owns opaque,
non-empty, null-free `Path`; domain filesystem/environment operations consume
it while the deliberately low-level `std.io` host boundary retains strings.
`std.time` owns signed nanosecond `Duration`, monotonic `Instant`, and
wall-clock `SystemTime`, with explicit unit construction/conversion and
`Duration`-based sleep/timeout. `std.net` owns a validated 0–65535 `Port`;
`anyPort` names the special zero listening request. `std.process` owns a
validated immutable `Process` request plus opaque `ExitCode`, using
Haskell-style `ExitSuccess`/`ExitFailure n` rendering. HTTP keeps `Url`,
`Header`, `Status`, `Request`, `Response`, and `HttpLimits`
representations opaque; named validation, accessors, and immutable policy
transformations are the public construction paths.
Consequences: Domain APIs no longer accept an integer in the wrong unit or a
raw path/port by accident. Host conversions occur once immediately around the
existing primitive, so no compiler primitive, second runtime representation, or
compatibility surface is added. `SystemTime` is added alongside the originally
named V2 types because treating Unix epoch time as `Instant` would make the
locked clock distinction false. Existing callers migrate mechanically and
generated type/API snapshots expose the final typed contracts.

## #148 — 2026-08-25 — V2 — Finite data exposes units and linear construction
Context: Public List transformations still used source recursion that could
consume the managed stack on ordinary user-sized input. Text helpers commonly
converted packed UTF-8 to `[Char]`, which allocated per scalar and obscured the
difference between byte offsets, Unicode scalar indices, and displayed
graphemes. Repeated `String` or `Bytes` append was the only compositional
construction path and could become quadratic.
Decision: Every public finite List transformation is stack-safe and preserves
its documented left-to-right observation order. `String` remains valid packed
UTF-8 and exposes separately named scalar-indexed and exact byte-indexed
operations; `Bytes` remains arbitrary packed bytes. Strict UTF-8 decoding is
the default and retains the invalid byte offset, while lossy decoding is an
explicitly named replacement operation. Packed search and slicing primitives
scan the VM representation without constructing language lists. Opaque
`TextBuilder` and `BytesBuilder` values form monoidal concatenation trees:
combination is constant-time and finalization uses an explicit work list plus
one bulk packed construction, preserving order without call-stack growth.
Byte-set scans use a fixed 256-entry membership table so their cost is linear
in source plus needle-set size.
Consequences: Large strict finite transformations and deeply skewed builder
plans remain stack-safe; text/byte call sites must state their indexing unit;
and parsing or rendering code has a linear construction path without exposing
builder constructors. Scalar length intentionally does not claim grapheme
length: a future grapheme API must implement an accepted Unicode segmentation
standard and receive its own explicit name. No approximate grapheme operation,
normalization policy, compatibility alias, dependency, or second text
representation is introduced by this slice.

## #149 — 2026-08-25 — V2 — One strict pull protocol owns incremental resources
Context: Handles already supported incremental reads, but every future file,
HTTP, process, socket, directory, and parser facade would otherwise have to
invent its own callback or chunk protocol. A producer thread and queue would
also hide buffering, reorder failure timing, and consume runtime machinery even
when demand is sequential.
Decision: `Stream scope e a` is the single opaque strict pull representation.
`next` performs exactly the current `IO e` pull and returns completion or one
value with the remaining stream. Transformations preserve order and typed
errors; `take` never over-pulls, chunking states its maximum buffer, and List
collection is explicitly bounded. Pure List/Text/Bytes sources use the neutral
scope `()`. Resource owners expose a callback universally quantified over
`scope`; the implementation may instantiate that erased phantom with `()`, but
the caller must work for every scope and therefore cannot return the supplied
stream. Each producer hides its raw resource and brackets the entire callback
rather than exposing a generic resource-to-stream helper that could emit the
resource itself. `withFileByteStream` is the first such producer and closes on
success, typed failure, defect, interruption, and early callback return.
Consequences: Demand itself supplies backpressure, with no producer thread,
queue, prefetch, lazy List, finalizer, or second stream protocol. A
resource-backed stream is documented as single-consumer because Solveig has no
linear type that prevents pulling the same value twice. Future std producers
reuse the same algebra and lifetime boundary; concurrent buffering or ordering
must be an explicit combinator with its own policy. One packed byte-boundary
character primitive lets the text adapter advance through UTF-8 without
allocating `[Char]`; no dependency or new runtime resource representation is
introduced.

## #150 — 2026-08-26 — Test speed preserves coverage and isolation
Context: The warm workspace suite took several minutes primarily because test
orchestration compiled the same projects repeatedly, compiler-heavy fixtures
were unevenly distributed across shards, and debug-only workspace code ran
large compiler and VM workloads without any optimization. A global optimized
test profile improved execution but unnecessarily rebuilt every third-party
dependency.
Decision: Preserve the existing test surface and process isolation while
removing duplicate checks within a test. Independent fixtures may run as
independent tests; retained compilations may be reused only inside one test and
one project. Runtime goldens keep four parallel shards, assigned by measured,
reviewable integer weights, with an invariant that every fixture appears
exactly once and opt-in timings for recalibration. Use `opt-level = 1` only for
Solveig workspace packages in the test profile; external dependencies keep the
default. Targets proven to contain no unit tests do not build empty harnesses;
workspace libraries proven to contain no Rust doctests do not launch empty
rustdoc test targets.
Concurrency fixtures synchronize completion explicitly instead of treating
busy-work or wall time as a join.
Consequences: Warm feedback is substantially faster without deleting tests,
sharing compiler state across tests, changing snapshots, or adding a cache
whose invalidation could hide failures. Adding an unusually expensive runtime
fixture may require updating its documented weight using opt-in measurements.
Profile changes carry a one-time rebuild of workspace crates, but dependency
rebuild cost remains bounded. Test speed work does not authorize production
semantic changes or replacement of starter-prompt quality gates.

## #151 — 2026-08-26 — V2 — Persistent hash collections stay pure, opaque, and deterministic
Context: V2 already had persistent AVL-backed `Vector`, ordered `Map`/`Set`,
and a two-list `Queue`, but no hash collections. Adding a VM hash-table object
would create mutable runtime ownership, duplicate ordinary algebraic storage,
and make persistence or deterministic observation harder to state. The ordered
map also exposed a one-off `Entry` product despite the language's complete
tuple syntax.
Decision: Implement opaque `std.hashmap.HashMap` and `std.hashset.HashSet`
entirely in Solveig as persistent bitmap-indexed 32-way hash tries. Trie nodes
cache their entry count, compact children behind a bitmap, inspect at most
thirteen five-bit fragments of the machine-sized hash, and retain explicit
collision buckets. Updates copy only the bounded search spine and share every
untouched node. A full-hash collision has documented linear bucket cost. Keep
the measured AVL and two-list representations unchanged. Replace
`std.map.Entry` with ordinary `(key, value)` tuples across the shipped surface.
`toList` and folds use ascending trie fragments plus collision insertion order;
`toAscList` and `Show` sort through the ordered map when canonical key order is
required. Hash-map and hash-set hashing combines entry hashes commutatively
with size, so it is linear, order-independent, coherent with equality, and does
not add an unnecessary `Ord` constraint. `HashSet` deliberately has no
`Functor`, because changing an element may change its hash.
Consequences: Solveig now has one structurally shared persistent collection
family with tuple vocabulary and lawful `Foldable`, `Traversable`, `Eq`,
`Show`, `Hashable`, `Semigroup`, and `Monoid` instances wherever each
abstraction permits them. Adversarial collisions, signed hash boundaries,
ordered-map model agreement, persistence, canonical equality/hash/rendering,
and 10,000-entry behavior are hermetic runtime contracts. No compiler
primitive, VM representation, dependency, randomized process state, unsafe
code, or compatibility alias is added; a future key type including `BigInt`
participates through its ordinary `Hashable` instance.

## #152 — 2026-08-26 — V3 — Path and filesystem APIs share one typed, scoped boundary
Context: The low-level handle and whole-file primitives accepted `String`, text
decoding collapsed into `HostError`, and callers had no platform path algebra,
atomic replacement, or scoped text/line streams. Requiring an arbitrary total
size at every ordinary file read would make the safe facade unpleasant, while
decoding each byte chunk independently would incorrectly reject a Unicode
scalar split across reads. A line stream implemented by repeatedly appending
packed bytes would also become quadratic for long lines.
Decision: `std.path.Path` stays opaque and owns pure host-backed joining,
parent/name/extension queries, lexical `normalise`, and absolute/relative
classification. Export both `joinPath` and Haskell's right-associative `(</>)`
at precedence five. Normalisation never accesses the filesystem or resolves
symlinks. `std.fs` is the application facade: concise unrestricted strict
reads coexist with explicit `*Limited` variants; all operations accept `Path`;
and `FsInvalidUtf8 Path Utf8Error` remains distinct from `FsHostError`.
Byte, UTF-8 text, and LF/CRLF line producers reuse the V2 rank-2 scoped
`Stream`; positive chunk sizes bound each host read rather than the complete
file. A pure `bytesUtf8ValidPrefix` primitive distinguishes an incomplete final
scalar from malformed UTF-8 so text chunks retain at most three boundary bytes.
Line assembly uses `BytesBuilder`, scans each incoming chunk once, and packs
once per emitted line. Atomic text/byte writes create and sync a collision-safe
sibling temporary file, preserve existing permissions when observable, and
publish with one host rename. On failure they remove the temporary and leave
the previous destination untouched; a host that cannot atomically replace an
existing destination returns a typed failure rather than falling back to a
delete-and-rename gap.
Consequences: Trusted small files remain one-call operations without mandatory
limits, while untrusted and large inputs have explicit bounded/scoped paths.
UTF-8 offsets are absolute across chunk boundaries, blank lines are retained,
and resource cleanup remains bracketed across success, typed failure, defect,
interruption, and early return. Path behavior follows the compilation host
without hand-written separator rules. Atomic visibility is promised only when
the host's replace-by-rename supports it; directory-entry durability after a
power loss is not claimed. No package, dependency, global state, finalizer,
producer thread, lazy IO representation, or second stream protocol is added.

## #153 — 2026-08-27 — V3 — Strict processes use typed configuration and binary-safe capture
Context: The existing process facade exposed only program and arguments,
captured both streams as strict UTF-8, could not supply input or configure the
child environment and working directory, and offered no typed timeout. A
single positional `Process` constructor with many same-typed fields would make
configuration difficult to review. Type aliases would improve signatures but
would neither label runtime slots nor prevent same-typed values from being
swapped. Pretending that a completed byte buffer is a live process stream would
also violate the scoped-stream and bounded-memory contracts.
Decision: Keep `Process` opaque and represent its internals with semantic
Solveig data types for the command, working-directory policy, inherited-or-
empty environment base plus normalized changes, standard input, and separate
stdout/stderr retention policies. Builders validate program, argument, and
environment strings and pass arguments directly without a shell. Relative
working directories and executable paths are resolved from the runtime's
logical cwd; inherited environment starts from the runtime's logical
environment, then removals and sets are applied deterministically. Strict
results retain arbitrary `Bytes`; UTF-8 decoding is explicit and returns
`Utf8Error`. Captured streams may be unbounded or share an explicit
per-captured-stream limit, while discarded streams are still drained
concurrently without retaining bytes or consuming that limit. Nonempty stdin
is written by a scoped pipe worker while stdout and stderr are drained by two
more scoped workers. The worker retaining sole `Child` ownership observes
cancellation and pipe failure, terminates the direct child, and always waits
for it. `runProcessTimeout` is expressed through the existing structured
timeout so expiry follows the same cancellation/reaping path. Add lawful byte
equality so the opaque request and result types can retain their `Eq`
instances.
Consequences: The ordinary API is concise, immutable, binary-safe, and clear
without record syntax or a builder object, and the host boundary remains one
owned request with no VM references. Strict capture still necessarily retains
selected complete outputs; callers handling untrusted data use a finite limit
or discard a stream. Genuine live stdin/stdout/stderr streaming remains the
next V3 process slice and must use a long-lived scoped child-resource protocol
with chunk backpressure, early-close cleanup, cancellation, and reaping; it is
not simulated with post-completion buffers. No dependency, package, shell,
ambient global, unsafe code, finalizer, or second cancellation mechanism is
added.

## #154 — 2026-08-27 — V3 — Live process pipes are scoped, demand-driven, and directly reaped
Context: Strict capture cannot support interactive stdin or bounded processing
of untrusted output, and presenting completed buffers as streams would provide
neither bounded memory nor backpressure. Portable blocking child pipes also
cannot share one worker: a read blocked on one pipe would prevent the other
pipe from draining, while long-lived children cannot occupy the bounded pool
that must continue serving unrelated host operations.
Decision: Add opaque `ProcessHandle scope` through a rank-2 `withProcess`
callback, reusing the one V2 `Stream` protocol. A positive scope chunk size
bounds every stdout/stderr pull and every streamed-stdin write. Captured pipes
perform exactly one read per pull with no prefetch; discarded pipes drain
eagerly; stdin writes acknowledge only after `write_all` and flush, and an
explicit idempotent close delivers EOF. One manager thread has sole `Child`
ownership, while independent command-driven pipe threads permit stdout and
stderr to progress concurrently. Runtime requests keep their existing typed
`RequestId`; cancellation tombstones the request, signals the child manager,
and late completions cannot wake another green thread. Scope cleanup removes
the monotonic child identity, terminates and waits when needed, shuts down and
joins every pipe thread, then completes. `waitProcess` preserves unread pipes;
`terminateProcess` reaps and leaves captured pipes readable to EOF.
Consequences: Interactive and large-output children have real bounded-memory
streaming, backpressure, structured timeout/interruption cleanup, and compile-
time escape prevention without a second stream, timer, cancellation path, or
async runtime. Consumers must drain two potentially large captured streams
concurrently or explicitly discard one. The portable blocking implementation
uses one manager and up to three pipe threads per live child, so programs
should bound simultaneous scopes with structured concurrency; it makes no
parallel-speed claim. Ownership remains direct-child only: descendants started
by that child are outside the reaping contract. No dependency, package,
unsafe code, finalizer, shell, or ambient global is added.

## #155 — 2026-08-28 — V3 — Time stays typed and host entropy stays separate from seeded generation
Context: L4 already provided one scheduler-owned clock and explicit SplitMix64
state, while V2 wrapped clock readings in `Duration`, `Instant`, and
`SystemTime`. The practical V3 audit found three remaining gaps: duration unit
construction could overflow through ordinary `Int` multiplication, the
seconds conversion was missing, and the only fresh generator used a predictable
clock seed even though applications also need cryptographic keys, tokens, and
nonces. Treating host entropy as another `StdGen` seed would blur deterministic
and security semantics, and implementing platform syscalls or `/dev/urandom`
paths directly would be non-portable host plumbing.
Decision: Keep `TimerClock`, timer deadlines, `RandomSeeder`, and SplitMix64
unchanged. Duration construction and clock subtraction saturate at signed
nanosecond bounds, and every public numeric boundary has a unit-bearing name,
including `durationToSeconds`. Add
`secureRandomBytes : Int -> IO SecureRandomError Bytes` as a separate effect.
Negative counts fail before host work; host failures retain `HostError` inside
the domain error. The primitive carries only a byte count, runs on the existing
bounded IO pool, reserves its initialized output buffer fallibly, and delegates
portable operating-system entropy access to `getrandom` 0.4.3. It never reads
or changes `StdGen`, `RandomSeeder`, a timer, or deterministic scheduler state.
Consequences: Clock domains and units cannot be mixed accidentally, extreme
duration conversions do not reach an overflowing integer operation, seeded
programs and tests retain stable published sequences, and security-sensitive
callers have an explicitly nondeterministic typed API. Cryptographic bytes are
not reproducible under captured execution, while `newStdGen` remains
predictable and explicitly unsuitable for security. The maintained dependency
replaces platform-specific entropy code; no second worker pool, timer,
scheduler, global generator, heap representation, unsafe block, or random
number distribution API is added.

## #156 — 2026-08-28 — V3 — Bounded traversal names order and testing threads explicit state
Context: `mapConcurrentlyBounded` bounded active workers and restored input
order, but its name did not distinguish that policy from completion order and
its job queue was sized to the complete input. Applications that wanted arrival
order rebuilt collectors around channels. `std.testing` supplied useful pure
assertions but no reproducible generated cases or resource-lifetime check,
despite the V3 requirement to extend the existing runner rather than add a
registration architecture. Raw `spawn` already has deliberately detached
semantics, while `withThread` already owns cancellation and joins cleanup; a
second runtime thread handle would not add an invariant.
Decision: Keep raw `spawn` only in `std.thread` and retain `withThread` as the
basic structured scope. Replace the ambiguous pooled-map export with
`mapConcurrentlyBoundedOrdered` and
`mapConcurrentlyBoundedCompletionOrder`. Both names select collectors over one
shared worker implementation, preserve `ConcurrentError e`, scope a feeder and
all workers, and use a job channel whose capacity equals active worker count;
the strict result channel is bounded by the finite input length. The first
observed worker failure cancels the feeder and peer workers and waits for their
cleanup. Add opaque `std.testing.Gen a` as a pure
`StdGen -> (a, StdGen)` transition with fixed-value, mapping, pairing,
inclusive-integer, and fixed-length-list combinators. `checkProperty` requires
an explicit positive case count and initial `StdGen`, returns the next state on
success, and reports the one-based failing case and shown value. `assertIO` and
`assertWithResource` preserve the action error type; the resource form delegates
lifetime to the existing `bracket` implementation.
Consequences: Call sites state whether output order is input or completion
order, queued work is backpressured without a second queue runtime, and the
strict result remains necessarily linear in the finite input. Reusing a seed,
generator, and case count reproduces a property run exactly; there is no
ambient generator, shrinking framework, global registry, discovery convention,
or second runner. Resource checks inherit cleanup under success, assertion
failure, typed failure, defect, and interruption. No VM primitive, scheduler,
channel representation, dependency, unsafe code, or global state is added.

## #157 — 2026-08-28 — V3 — Parser facades preserve error domains and JSON codecs share one value boundary
Context: The generic parser and bounded JSON engines were already correct, but
ordinary complete text, byte, and token-list calls still repeated adapter
plumbing, and effectful scoped streams had no direct bridge to the pure
feedable cursor. JSON exposed direct `Decoder` values without the symmetric
encoding, heterogeneous record, tagged-variant, path, default, or exact-Int
surface required by V3. Replacing direct decoders with a tree-only design would
discard U3.2's measured boundary; putting effectful pulls inside `Parser` would
duplicate `std.stream` and mix resource failures with grammar failures.
Decision: Add complete `parseText`, `parseBytes`, and `parseTokenList` facades
over the existing inputs. `parseStream` accepts the existing
`Stream scope e [token]`, pulls only after `Awaiting`, preserves producer
failure as `IO e`, and returns grammar rejection as
`Either (ParseError custom) value`; it feeds the existing persistent
`StreamInput` and introduces no parser-owned IO source. Extend `Decoder` with a
pure path-aware `Json -> Either JsonError a` interpretation while retaining its
direct byte parser. Primitive, homogeneous-array, and homogeneous-object
decoding remain direct. `FieldDecoder` uses one already-bounded `JsonObject`
only where heterogeneous fields require name-directed composition. Add
required, optional, explicitly defaulted, and tagged field combinators with
field/index paths. Add contravariant `Encoder`, `FieldEncoder`, and
`VariantEncoder` values that construct the existing `Json` representation and
delegate all escaping, ordering, and resource policy to the existing renderer.
Add `jsonNumberToInt`, interpreting the retained decimal and exponent exactly
with checked signed-Int accumulation and no Float conversion.
Consequences: Common parser entry points are concise, scoped parsing retains
rank-2 lifetime and typed upstream errors, and JSON domain codecs are symmetric
without a new parser, stream, builder, renderer, scheduler, or runtime
primitive. Missing, null, malformed, and defaulted fields remain distinct;
nested failures identify their JSON path while syntax failures retain their
byte position. Direct bulk decoding remains available for homogeneous data,
and record/tagged composition pays for one bounded tree only at its explicit
heterogeneous boundary. Encoding reuses deterministic ordered maps and the
existing limit-aware renderer. No dependency, unsafe code, global registry,
ambient state, dynamic type, or second JSON representation is added.

## #158 — 2026-08-31 — V3 — Typed decoder validation and direct container paths
Context: The initial #157 codec implementation still used `Decoder a`, while
the phase requires `Decoder e a`. It also lost outer paths when a direct array
or object contained a record decoder. A fixed exponent cap incorrectly rejected
valid exact integers represented by more than 2,048 fractional digits, and the
new value-array traversal used non-tail recursion. The streaming prose implied
checkpoint-based reclamation that the existing persistent StreamInput does not
perform.
Decision: Complete the codec as opaque `Decoder e a` and `FieldDecoder e a`.
`DecodeError e` distinguishes existing `JsonError` policy failures from
`CustomDecodeError path e`; `validateDecoder` preserves application data without
requiring Show, and `mapDecoderError` changes only that data. `decodeJson` returns
the existing ParseReply with DecodeError; `parseJson` retains JsonError. Add
`std.parser.mapCustomError`, transforming eventual custom failures while keeping
consumption, positions, expected sets, contexts, and suspended continuations.
Reuse the existing JSON array/object parser loops with an error injection and
index/key-selected element parser. Both direct and tree decoding carry the same
field/index paths; direct syntax diagnostics additionally use existing parser
contexts. No decoder is forced through a whole-document tree. Use tail-recursive
accumulators for array value conversion, lawful Either fmap rather than a local
copy, and clamp exponents relative to significand length plus Int's 19 decimal
digits. State explicitly that parser feeds retain all supplied tokens until
parsing ends: cut reduces backtracking work, not storage. Encoding constructs
existing Json data; numberEncoder validates spelling, raw jsonEncoder passes
through, and final rendering enforces limits and revalidates numbers.
Consequences: Typed validation composes through fields, arrays, objects, and
tagged variants without rendering application failures to strings. Ordinary
non-validating decoders use `Decoder () a`. Tests cover direct/value path
agreement, mapped errors, encoder conflicts, scoped three-byte file feeds,
early rejection without read-ahead, suspended error mapping, exact long numbers,
and a 20,000-element value-codec round trip. Public/inferred API snapshots and
the new fixture output changes are intentional; prior parser/JSON outputs
remain unchanged. There is no new runtime mechanism, stream, builder, parser,
dependency, unsafe code, or global state.

## #159 — 2026-08-31 — V3 discovery — Callable projection alias arity needs separate repair
Context: Exercising `encodeJsonValue` found a runtime ICE after successful core
verification. It minimizes independently of JSON to a data constructor holding
`a -> Bool`, a projection `runBox (FunctionBox f) = f` annotated
`forall a. FunctionBox a -> a -> Bool`, a same-signature alias `applyBox = runBox`,
and `applyBox (FunctionBox (const True)) ()`. Execution reports
`ICE: over-application of function reference (arity 1, got 2)`; this is a compiler
or callable-metadata defect, not an invalid source program.
Decision: Do not add codec-specific runtime behavior or widen the current slice
into a compiler repair. Use explicit applications in codec eliminators:
`encodeAt (Encoder f) value = f value` and the analogous decoder projection.
Keep point-free definitions elsewhere. Record the minimal reproducer in the
unscheduled Backlog for owner-approved canonical callable-arity repair.
Consequences: The completed codec APIs execute correctly, including scalar and
large-array encodeJsonValue and typed decodeJsonValue. The independent alias
defect remains open and is not claimed fixed; no runtime change or test weakening
is included in this slice.

## #160 — 2026-08-31 — V3 — Scoped HTTP downloads reuse worker-owned handles
Context: HTTP currently returns only a bounded, fully buffered response. Its
chunk helpers slice that completed value and cannot provide network backpressure.
Decision: Complete the response-download half first. `withResponse` and
`withResponseWith` bracket a rank-2 callback over the existing `Stream` algebra.
One worker-owned HTTP body occupies the existing monotonic Handle table; only
bounded byte reads and close are used by std. Header acquisition and strict
requests share one ureq request/TLS/redirect implementation. Total response-byte
accounting is host-owned, including the one-byte overflow probe, so repeated
pulls cannot reset the bound. No producer, extra thread, timer, or scheduler is
introduced. The body is dropped on close without draining unread content.
Consequences: Demand drives each read, but ureq may retain its bounded protocol
buffer. A blocked host read remains bounded by the original whole-request host
timeout; scoped cleanup waits behind that read and is not instantaneous.
Callbacks must use the stream as a single consumer. Strict uploads retain their
existing semantics; streamed/file/builder upload bodies and explicit replay
policy are the next slice, not claimed complete by scoped downloads.

Audit findings: ureq's body reader wraps deadline failures in an Other-kind
io::Error. Normalize that exact typed cause to TimedOut for both strict and
scoped body reads, preserving the existing HostError vocabulary. The scoped
fixture also reaches the independent callable-arity defect with a curried
tuple-pattern lambda passed to Stream.fold; a named two-argument equation
avoids the trigger. No callable/compiler fix is included.

The immediate callback-defect test exposed a real shared bracket regression:
strict evaluation called `use resource` before installing `finallyIO`, so a
defect constructing that action could bypass release. Defer both callback
applications through the existing bind/pure machinery inside the installed
scope. This repairs the common resource owner rather than adding an HTTP-only
cleanup path; no scoped-process protocol or runtime unwinding semantics change.

## #161 — 2026-08-31 — V3 owner request — Practical HTTP options and body replay
Context: The owner requested completion of HTTP uploads and a high-level public
surface comparable in usability to Python Requests. HttpLimits currently mixes
transport settings with response storage policy, and its 8 MiB total cap also
applies to scoped streams. Ureq 3.4.0's automatic redirect path refuses replay
for body-bearing methods, so it cannot alone provide the intended repeatable
body contract.
Decision: Draft URL-only common verbs and optional HttpOptions, with separate
buffered response limits and optional streamed transfer quotas. Preserve one
scoped Stream, typed errors, maintained framing/TLS, and the completed response
cleanup. Complete bytes/text, builder, file, JSON/form, and scoped-stream input,
with explicit repeatable-body versus one-shot replay behavior. The detailed
implementation and acceptance draft is HTTP_REQUESTS_DESIGN.md. This is not a
completed public migration yet, and no new dependency is added without approval.
OPEN QUESTION: May solveig-vm directly depend on the maintained `url` crate for
relative redirect resolution and query/form encoding? It already exists in the
workspace lockfile, but LIBRARIES.md requires owner approval for this new direct
VM dependency. The alternative of hand-writing URI resolution would contradict
the maintained-library policy. Approval was requested asynchronously.

## #162 — 2026-09-01 — V3 owner approval — Use `url` for HTTP URL semantics
Context: Decision #161 left relative redirect resolution and query/form
percent-encoding blocked on approval of a new direct solveig-vm dependency.
The crate was already present transitively in Cargo.lock, but direct ownership
still required explicit approval under LIBRARIES.md.
Decision: The owner approved adding `url` where needed. Add `url` 2.5.8 directly
to solveig-vm and use it for absolute HTTP/HTTPS URL parsing, ordered duplicate
query/form encoding, and RFC relative `Location` resolution. Keep public URL,
request, replay, error, and scope policy in std.http; do not expose the Rust
crate or reproduce its generic URL model in Solveig.
Consequences: Maintained URL semantics replace hand-written redirect joining
and percent encoding without adding a client, timer, scheduler, global state,
or unsafe code. Ureq remains the sole HTTP/TLS transport. Dependency adoption
and its acceptance evidence belong to the completion entry for #161.

## #163 — 2026-09-01 — V3 — Requests-like HTTP options and joined scoped uploads
Context: The completed scoped-download half still exposed a limits-first
request builder, supported only strict optional bytes on input, and delegated
body redirects to ureq's refusal path. The owner requested a high-level API
comparable in everyday usability to Python Requests, questioned limits in the
primary user surface, approved `url`, and asked that idiomatic `.` and `$`
reduce Solveig call-site parentheses.
Decision: Replace the old request value and `HttpLimits` facade with direct URL
string verbs plus optional immutable `HttpOptions`. Keep practical finite
buffer/deadline defaults out of the simple call. Model request content as a
closed empty/bytes/text/builder/file/JSON/form choice; pass scoped `Stream`
input separately so reusable options cannot capture a live scope. Separate the
strict buffered-body cap from the optional scoped total quota and mandatory
per-pull bound. Reject transport-owned framing headers before host work.

Decode one semantic `HttpRequestBody` at the VM boundary. Use `url` for query
and form encoding, relative redirect resolution, and origin comparison, while
ureq remains the sole framing/TLS client. Run one original deadline across all
attempts. Permit replay of retained strict/builders/form/JSON/text and rewind
the same opened file; reject replay under `NoReplay` and for every one-shot
stream. Apply standard 301/302/303 method changes and strip Authorization,
Cookie, and Proxy-Authorization across origins.

Bridge synchronous streamed upload with one explicitly owned, joined host
thread per live upload. A one-slot command channel and the existing completion
table turn each host `Read` into one Solveig demand; at most one supplied chunk
is retained. Reuse monotonic `HandleId`, `HttpBody`, ordinary IO cancellation,
and `bracket`. The owner thread keeps the eventual response body, so no host
body crosses owners. Close wakes a source wait, discards late results, and
joins on success, failure, defect, cancellation, early exit, or interrupted
cleanup. Do not add a scheduler, timer, pool, async runtime, connection client,
global state, upload generator, or second stream representation.
Consequences: Ordinary requests are `get url`, `post url`, or a `With` verb
over named options; advanced byte policy remains available without dominating
the API. JSON/form/text defaults, builder/file input, query encoding, redirect
replay, scoped uploads, and response scopes share one typed policy. Hermetic
tests cover partial source failure, direct cancellation after demand,
cross-origin credential stripping, continued use after cleanup, and the prior
download/framing/TLS/timeout matrix. The upload owner may still wait for a host
syscall to reach the original request deadline; instantaneous syscall
cancellation is not claimed. No automatic retries, cookies, multipart/session
client, disabled TLS verification, or HTTP server framework is added.

## #164 — 2026-09-02 — V3 — Scoped TCP, typed DNS, and bounded UDP datagrams
Context: The remaining public networking module exposed the compiler-known raw
`Socket` identity directly, made callers manually bracket listeners and
connections, accepted host and port data at primitive-shaped call sites, and
returned only the resolver's first IPv4 result. The existing single `mio`
event loop already owned nonblocking TCP resources, while UDP had no language
surface. General raw TLS also lacked a deliberate platform-trust/configuration
API and would require approval for direct TLS dependencies; the completed HTTP
client already has independently verified HTTPS.

Decision: Keep compiler-known `Socket` and its close/read/write primitives
package-internal. Expose opaque `IpAddress`, typed `Endpoint`, and rank-2 scoped
`TcpConnection`, `TcpListener`, and `UdpSocket` values from `std.net`.
`resolveHost` returns every distinct system result, ordered IPv4 before IPv6;
hostname TCP connection and UDP send resolve and try those addresses in order.
Listeners and datagram sockets bind IPv4 loopback for hermetic local services,
return a validated actual `Port`, and close unconditionally through the shared
bracket machinery. TCP exposes one bounded read per demand and a scoped
`Stream`; it does not add buffering or read-ahead.

Extend the existing socket loop with a closed datagram entry and FIFO bounded
read/write requests. One send corresponds to one RFC 768 message. One receive
allocates only the validated maximum plus one detection byte, returns the
complete payload and typed source endpoint, and consumes then rejects an
oversized message rather than silently truncating it. Empty UDP messages remain
valid. Cancellation removes only its pending operation; close fails remaining
waiters through the existing completion path. Encode the send primitive's host,
port, and bytes as one semantic tuple so adding the IO action does not widen the
48-byte heap-object invariant. No second poller, scheduler, timer, socket
thread, async runtime, unsafe code, global state, or dependency is introduced.

Consequences: TCP/UDP resources and their derived streams cannot escape their
callbacks, DNS exposes meaningful address values rather than ambiguous strings,
and datagram boundaries/source identity are explicit. The raw host layer still
uses strings and integers only after typed std.net validation. General raw TLS
is deliberately the next networking design slice, not silently approximated by
the HTTP client's configuration. Its trust roots, server-name validation,
configuration type, dependency ownership, and scoped transport composition
need explicit design and owner approval before implementation.

Audit finding: verifying the shipped Release Radar example exposed an older
non-exhaustive `FsError` adapter after the filesystem error domain grew. Add the
total fallback mapping required by the existing public error type; no filesystem
API or behavior is redesigned in this slice.

## #165 — 2026-09-02 — V3 design — Scoped raw TLS over the existing TCP transport
Context: Decision #164 deliberately left general raw TLS as the next networking
slice. The completed HTTP client verifies HTTPS independently through ureq, but
there is no reusable TLS byte-stream API. The existing `mio` socket subsystem
already owns nonblocking TCP, FIFO reads and writes, cancellation, close, and
request completion. A second TLS thread, poller, timer, or socket identity would
duplicate those mechanisms. Rustls 0.23.43 and rustls-platform-verifier 0.7.0 are
already locked transitively through ureq, but neither is an approved direct
dependency. Rustls also requires `Arc<ClientConfig>` at its connection boundary,
while CODE_GUIDE.md otherwise bans Arc.

Decision: Design a client-side `std.tls` module that composes inside the existing
rank-2 TCP bracket. Its ordinary entry point accepts a hostname and typed `Port`,
uses that hostname for certificate/server-name verification, and uses platform
trust. An optional immutable `TlsOptions` value permits an explicit verified
server-name override and replaces platform trust with caller-supplied PEM trust
anchors for hermetic services and private PKI. Do not expose disabled
verification, ambient mutable configuration, a generic Rustls model, or a
server API in this slice. `TlsConnection scope` wraps the scoped TCP connection;
bounded reads, full binary-safe writes, and a demand-driven `Stream` mirror the
completed TCP ergonomics while retaining a distinct typed `TlsError` domain.

At the host boundary, add one semantic TLS-upgrade request for an idle connected
TCP socket. Store the Rustls client session beside that socket and drive
handshake, encrypted reads, encrypted writes, cancellation, and close-notify
from the existing readiness loop. Preserve the existing socket id, queues,
completion table, and close path. Configure a finite Rustls plaintext buffer;
never complete a public write while its encrypted output remains buffered.
Handshake failure or interruption occurs inside the already-installed TCP
bracket, so cleanup still closes the underlying socket. Custom PEM parsing,
platform-root lookup, and server-name validation remain host mechanisms; std.tls
owns their typed configuration and user-facing context. HTTP continues to use
ureq unchanged.

Hermetic acceptance uses a checked-in, time-valid localhost certificate for
`example.com`, connects to loopback with an explicit verified name and custom
trust anchor, and covers partial binary IO, bounded demand, hostname rejection,
invalid trust configuration, cancellation, cleanup/reuse, and scope escape. A Rustls server
in the Rust integration fixture avoids public internet and wall-clock sleeps;
no certificate generator dependency is needed.

Owner approval: Add direct `rustls` 0.23.43 and `rustls-platform-verifier`
0.7.0 dependencies to solveig-vm, plus `rustls` 0.23.43 as a root development
dependency for the hermetic server fixture. The narrow
`Arc<ClientConfig>`/`Arc<ServerConfig>` ownership required by Rustls is approved
at those library boundaries only. No Arc-backed VM state, sharing abstraction,
or global client configuration is introduced.

## #166 — 2026-09-04 — V4 — One typed public facade per domain
Context: The repository-wide Prelude and standard-library export inventory
found four residual boundary problems after V3: JSON invariant-bearing values
had public positional constructors; `std.io` duplicated the final filesystem
API with string paths and weaker errors; the separate `std` package imported
every compiler primitive through public `prelude.prim`, exposing raw socket and
child-process identities plus host request tuples; and six sentinel-oriented
byte scanners exposed parser implementation policy. The owner also required
the concurrency and networking tutorials to teach the actual model to working
programmers or CS students rather than merely list functions.

Decision: Make `JsonNumber` and `JsonLimits` opaque. Validate exact numbers at
construction, including a limit-aware constructor, and change each JSON limit
through a named immutable transformation. Reduce `std.io` to explicit handles
and buffering; `std.fs` exclusively owns typed `Path` whole-file and scoped
file-stream operations. Seed non-Prelude compiler terms and the compiler-known
`Socket` and `ChildProcess` types into a new `std.prim` module. Its empty export
list uses existing package visibility so sibling standard-library modules can
implement public facades while applications cannot import raw resources or
request encodings. Keep builtin IDs and VM operations unchanged. Default any
future unclassified primitive to private std ownership so an omission cannot
publish a host operation. Retain only scalar/text, `Eq Bytes`, console, and
generic effect machinery in `prelude.prim` because those definitions implement
the implicit Prelude itself. Make the six byte scanners package-internal; JSON
and filesystem streaming continue using the same measured implementations.

Consequences: Applications have one meaningful boundary per domain: validated
JSON values and named policy; `Path`/`FsError` filesystem effects; scoped
process/network/TLS resources; and ordinary total byte operations. Existing
examples, tutorials, fixtures, generated projects, and snapshots migrate rather
than retaining compatibility aliases. Diagnostics prove that the old Prelude
socket import, direct `std.prim` host access, JSON representation construction,
and public byte-scanner import are rejected. The obsolete scanner-comparison
benchmarks are removed without running benchmarks because V4 makes no
performance claim. No new runtime value, request, scheduler, timer, worker,
generator, dependency, global state, or unsafe code is introduced. The
concurrency and networking tutorials now explain scheduling, structured
lifetime, backpressure, ordering, framing, TLS verification, HTTP ownership,
limits, and typed failure boundaries against hermetic examples.

## #167 — 2026-09-05 — documentation follow-up — Executable, layered tutorial curriculum
Context: The owner requested a second full tutorial pass suitable both for a
first-time Solveig reader and an experienced programmer, with realistic backend
and networking work, demonstrable concurrency benefits, concise idiomatic
source, and claims checked against implementation. The audit found two factual
defects: the IO chapter described strict `let` lowering as demand evaluation,
and the data chapter understated `finally` by omitting defect and interruption
cleanup. It also found that processes, clocks, randomness, collection choice,
and testing had little or no tutorial treatment; the concurrency project used
only timer-delayed arithmetic; and the HTTP fixture returned undecoded text.

Decision: Treat the nine chapters as one layered curriculum. Introduce each
surface with a beginner-readable mental model, retain exact professional
contracts for error channels, bounds, cancellation, framing, and ownership,
and label unsupported facilities instead of inventing them. Keep the
Requests-like HTTP verbs as the ordinary path with safe defaults; teach options
only at application policy boundaries. Demonstrate a client boundary that adds
query/header policy, checks status, and directly decodes JSON. Cover ordinary
API-client concerns—typed request bodies, authentication, pagination, finite
retry, rate limits, bounded fan-out, streaming downloads, TCP framing, TLS
verification, listeners, and UDP—while stating that Solveig has no high-level
HTTP server framework. Prove concurrency overlap with a channel barrier that
cannot complete under sequential traversal, rather than a timing assertion.
Add an executable testing package using example assertions, an explicitly
seeded property, and nonzero failure exit. Keep cryptographic host randomness
semantically separate from reproducible `StdGen` use.

Consequences: All five tutorial packages are formatter-owned and integration
tested; the loopback HTTP example now returns a decoded domain value, and the
concurrency example retains deterministic ordered output while proving actual
overlap. Documentation now covers strict evaluation, persistent collection
selection, filesystem/process ownership, clock domains, deterministic and
secure randomness, structured concurrency, HTTP client workflows, generic
parsing/JSON, testing, packages, and tooling without changing a public API or
runtime behavior. No dependency, timer, scheduler, worker pool, generator,
network transport, or server abstraction is added. TYPE_REGISTRY.md,
LIBRARIES.md, and architecture ownership remain unchanged because this
follow-up introduces no type, dependency, or implementation mechanism.

## #168 — 2026-09-09 — formatter follow-up — Structural layout before width compression
Context: The owner requested a formatter closer in quality to Fourmolu and a
canonical reformat of Prelude, std, examples, and tutorial projects. The Phase T
formatter passed its original 100-column round-trip gate, but its generic
source-depth cutoff could abruptly erase four-space nesting at narrow widths.
In layout-sensitive `do` code that was not merely unattractive: the changed
indentation could introduce a virtual semicolon and change the parsed program.
The generic token joiner also lacked deliberate broken layouts for module
selections, data constructors, conditionals, operator chains, long declaration
heads, lambdas, typeclass contexts, and instance-method equations.

Decision: Remove depth-based indentation compression. Mandatory syntactic
hierarchy always retains four-space nesting; width chooses legal document
breaks but never changes layout meaning. Add CST-directed documents for the
missing constructs. Module selections and long predicate lists use aligned
vertical delimiters. Data constructors, function heads, lambda parameters, and
instance equations break at semantic argument boundaries. Ordinary broken
operator chains use leading operators, while low-precedence `$` remains
trailing. Multiline `if` aligns `then` and `else`; `= do`, `<- do`, and `=> do`
remain connected; a `case` initializer breaks below `=`. Function heads are
grouped independently from bodies so one does not force irrelevant breaks in
the other. The formatter preserves written operators, parentheses, and
association rather than refactoring source.

Consequences: Round-trip, exact-comment, and idempotence verification now runs
at 40, 80, and 100 columns over every audited source and 256 generated nested
programs. Breakable-line width is enforced at 80 and 100. Forty columns is a
semantic hierarchy stress width because mandatory layout can consume the line;
an atomic continuation may exceed the target rather than being de-indented.
Prelude, std, examples, runnable fixtures, and tutorial projects are stored in
the resulting canonical style. `solveig-fmt` remains the sole formatter and
retains width as its sole option. No parser, runtime, public Solveig type,
dependency, configuration surface, or global state is added; TYPE_REGISTRY.md
and LIBRARIES.md remain unchanged.

## #169 — 2026-09-10 — editor follow-up — Context-correct completion and conservative hole fills
Context: The owner found that completion after a module-path dot and inside
import/export parentheses did not reflect the namespace being edited, a
function parameter disappeared exactly at the end of a partly typed prefix,
and typed holes could offer many unrelated fills. The audit confirmed four
distinct causes: ordinary completion treated every cursor as an expression
scope; selection lists therefore received the whole Prelude-backed candidate
pool; local visibility used a half-open expression span even though an editor
cursor sits just after the prefix token; and hole matching treated every
existential as a wildcard while reading constructors from the checker's broad
instance-support table. It also found that matching each argument independently
could mix incompatible instantiations of one polymorphic candidate.

Decision: Keep protocol-independent completion in `solveig-ide` and classify
the cursor by walking the existing CST position path. Ordinary expression
completion retains qualifier and lexical-scope filtering. Import and re-export
selections instead use the requested module's package-visible `ModuleApi`;
export and private selections use the current module's local view. Apply the
resolver's entity rules to the menu: constructors are selected through
`Type(..)`, methods through their class, and an entity already present in the
same list is suppressed. When a partly typed selection prevents checking,
retain labels, kinds, documentation, and visibility from the surface API and
add typed detail only when a `TypedModuleApi` exists. Accept the body-end cursor
boundary for local candidates. At the LSP boundary, add `(` and `,` alongside
`.` as completion triggers; the server remains a DTO adapter.

Make typed-hole edits proof-oriented rather than speculative. Do not suggest a
fill while the expected type retains an unsolved existential. Peel a
candidate's explicit sigma-type quantifiers once, reject predicates until the
hole fact carries evidence capable of proving them, match its result with one
substitution, and use that same substitution for every argument. Never guess
an unbound argument quantifier. Extend `HoleInfo` with the exact constructor
IDs source can name unqualified at that location. The driver derives those IDs
from local constructors plus each `ImportedTypedApi.unqualified` projection;
the checker still retains its broader constructor table for inference and
instance support, but that table no longer controls editor insertion text.

Consequences: Header completion remains useful in normal broken-while-typing
states, respects package visibility and module-selection grammar, and does not
leak unrelated keywords, Prelude names, constructors, methods, or already
selected entities. Expression completion sees a parameter at the cursor after
its typed prefix. Hole actions use coherent polymorphic instantiation in
ordinary and instance-method bodies, omit unresolved or constrained guesses,
and cannot expose opaque constructors; every exercised offered fill rechecks.
No dependency, parser, resolver rule, retained LSP state, cache, global
generator, or runtime mechanism is added.

## #170 — 2026-09-17 — public vocabulary — Low-level failures are `IOError`
Context: An ordinary `printLine` program inferred `IO HostError ()`. The type
was semantically correct, because console output may fail, but `HostError`
exposed runtime-boundary terminology and commonly suggested a network host.
The constitutional IO decision already names the default error `IOError`; the
later stable-cause redesign changed both its representation and its name even
though only the representation needed to change. Structurally reconstructing
arbitrary aliases in inferred types is not an alternative: transparent aliases
such as `UserId = Int` and `Port = Int` can have identical expansions with no
honest inferred choice between them.

Decision: Restore the familiar public names `IOError` and `IOErrorKind` while
retaining the stable cause, primitive operation, and diagnostic platform
message representation from Decision #146. Rename their accessors and every
public domain wrapper consistently: `FsIOError`, `ProcessIOError`,
`NetIOError`, `HttpIOError`, `EnvIOError`, `TlsIOError`, and
`SecureRandomIOError`; `concurrentIOError` is the explicit collapse for Task
workers. `Task a` is `IO IOError a`. Compiler-known names, constructor runtime
roles, VM allocation helpers, examples, fixtures, snapshots, and documentation
use the same vocabulary. Do not retain compatibility aliases. Inferred types
continue to show their canonical expanded type, so the motivating expression
is rendered `IO IOError ()`; this decision does not add ambiguous reverse alias
selection or special-case `Task` in the type printer.

Consequences: The migration is source-breaking but representation- and
behavior-preserving. Higher-level APIs still expose `FsError`, `NetError`,
`HttpError`, and the other domain-specific errors; only their low-level wrapped
cause changes spelling. The internal host/runtime boundary remains a valid
architecture term, but it no longer names the user-facing error. A negative
diagnostic proves `HostError` is absent, and inferred-signature coverage proves
the replacement is valid source. No type representation, runtime channel,
scheduler, timer, worker, dependency, alias mechanism, or error semantics is
added.

## #171 — 2026-09-20 — numeric foundation — Checked Int, exact BigInt, and explicit Float math
Context: The owner requested a friendly arithmetic and math surface, exact
large integers backed by a maintained Rust library, and contextual literals;
arbitrary-precision floating point was explicitly deferred. The earlier locked
scope excluded bignums and all constraint defaulting, while the existing `Int`
primitives silently wrapped and exposed only truncating host division through
monomorphic helpers. The existing `Float` surface lacked the elementary
functions needed for ordinary scientific, geometric, and backend work.

Decision: Keep `Int` as signed 64-bit but make arithmetic checked. Addition,
subtraction, multiplication, negation, absolute value, division overflow, and
power overflow raise the new catchable `IntegerOverflow` defect; division by
zero remains `DivisionByZero`. Add language `BigInt` backed only in
`solveig-vm` by `num-bigint`, with a Copy `BigIntRef` heap object and
generational side store so `Value` and `HeapObject` retain their size
invariants. Use `num-integer` for floor division and `num-traits` for explicit
conversions. Preserve exact large literal digits through distinct IR, closure
IR, and bytecode constant pools and parse them once at bytecode construction.

Whole-number literals use concrete expected `Int`, `BigInt`, or `Float`
contexts. While a numeric class application remains unresolved, the checker
defers the literal choice through the existing evar graph: ordinary whole
literals default to `Int`, out-of-range whole literals prefer `BigInt`, and a
remaining `Fractional` constraint selects `Float`. This is the sole exception
to the no-defaulting rule; unrelated ambiguous constraints remain errors.
Checked patterns rewrite a small whole literal to an exact BigInt pattern when
the scrutinee is BigInt. No implicit conversion of an already typed value is
introduced.

Extend the Prelude with representation-neutral `Num` magnitude/sign/power,
`Integral` floor `div`/`mod` and truncating `quot`/`rem`, `%`, `^`, `**`, and
instances for BigInt. `std.bigint` owns safe narrowing, finite conversion,
decimal/base-2-through-36 parsing, and radix rendering. `std.math` owns named
binary64 constants, roots, powers, exponentials, logarithms, trigonometric and
hyperbolic functions, rounding, classification, angle conversion, safe
truncating conversions, and combined absolute/relative comparison. Use `libm`
for elementary functions. Float remains IEEE binary64 and partial-ordered; no
BigFloat, `Ord Float`, global generator, duplicate scheduler/timer, or new host
effect is added.

Consequences: Existing code that relied on wrapping `Int` now receives an
explicit defect, and negative integer division has documented Haskell-style
floor semantics through `div`/`mod` while `quot`/`rem` preserves the truncating
alternative. The pre-existing deterministic `Hashable` mixer retains modular
machine-word arithmetic behind one package-internal `intMixHash` primitive;
wrapping is not exposed as ordinary user arithmetic. Exact integer work no
longer has to route through Float or text.
The runtime remains the sole representation/math owner, the checker remains
the sole literal-selection owner, and Prelude/std remain the public policy
layers. `num-bigint`, `num-integer`, `num-traits`, and `libm` are approved only
for this VM numeric boundary. Documentation and hermetic executable coverage
must include contextual selection, both division families, conversions,
radices, IEEE exceptional values, checked overflow, and GC-stressed BigInt
promotion.

## #172 — 2026-09-23 — example project — Deterministic sequential sphere ray tracer
Context: After completing the numeric foundation, the owner selected a small
ray tracer as the next example project. The example needed to demonstrate that
Solveig can express useful floating-point geometry and produce a real image,
without implying that green-thread concurrency accelerates CPU-bound work on
the current single-OS-thread VM. Adding an image codec, renderer dependency, or
parallel scheduler solely for a teaching example would duplicate existing
boundaries or misrepresent current execution semantics.

Decision: Add a self-contained `examples/ray_tracer` package that renders a
fixed 128-by-72 sphere scene as portable ASCII `P3` PPM. Use application-local
sum types for vectors, rays, spheres, intersections, and the camera; `std.math`
for roots and explicit numeric conversion; `TextBuilder` for linear-time text
construction; and scoped `withFile` output. Implement nearest positive
ray/sphere intersections, diffuse directional lighting, secondary shadow rays,
a sky gradient, and gamma correction. Keep the renderer sequential and explain
why CPU-bound green threads do not provide multicore speedup today. Generated
images live under an ignored bounded output directory and each run replaces the
same file.

Consequences: The example is deterministic, offline, dependency-free, and
teaches the core rendering pipeline with a directly inspectable file format. A
hermetic integration test copies the package to a temporary project, validates
the complete PPM shape and channel domain, and pins representative sky, sphere,
and ground pixels. The formatter corpus includes the source. The example adds
no compiler/runtime representation, public library type, scheduler, timer,
global state, host effect, or dependency; TYPE_REGISTRY.md and LIBRARIES.md are
unchanged.

## #173 — 2026-09-24 — ray tracer follow-up — Bounded scanline rendering and finite light transport
Context: Raising the example from 128-by-72 to 512-by-512 exposed a retained-
representation problem. The original renderer constructed one `TextBuilder`
for all 262,144 pixels before opening the output file. Six text chunks, builder
branches, and three rendered channel strings per pixel brought the live set
close to the VM's deterministic 4,194,304-object ceiling; `buildText` then
needed temporary list spines and correctly raised `HeapExhausted` after a full
collection. Raising `SOLVEIG_HEAP_LIMIT` proved capacity but would only hide an
unbounded application design. The owner also requested soft shadows,
reflections, and an explicit light model.

Decision: Render `P3` PPM through one scoped, block-buffered handle and retain
only one scanline builder at a time. Write the header once, build and write each
row, and tail-recurse only after the row action completes. Keep the shared
quadratic intersection calculation, but let shadow visibility stop at the first
blocker without constructing a full hit record. Make camera aspect ratio derive
from the requested dimensions and make zero-length normalization total.

Represent materials with albedo, reflection weight, and specular strength.
Represent the light as a colored finite-area source with position, radius, and
power. Average four fixed stratified samples for deterministic soft shadows,
Lambertian diffuse response, distance attenuation, and bounded specular
highlights. Trace mirror reflection rays from an epsilon-offset surface point
with a strict two-bounce budget. Reuse the decomposed world through recursive
tracing rather than rebuilding it for every bounce. Keep execution sequential:
the VM still has one CPU scheduler thread.

Consequences: A 512-by-512 render now completes with the default managed heap;
live rendering memory scales with scanline width rather than image area. The
fixed light pattern and bounded reflection depth make output and work
reproducible, while material and lighting parameters remain easy to teach and
modify. The capacity regression explicitly removes heap/GC overrides before
running and pins representative pixels. This follow-up adds only application-
local data types and reuses `std.math`, `std.text`, and `std.io`; it adds no
runtime mechanism, public library type, dependency, global mutable state, or
parallelism. TYPE_REGISTRY.md and LIBRARIES.md remain unchanged. Decision #172
remains the initial example record; this decision supersedes its resolution,
hard-shadow, and whole-image construction details.

## #174 — 2026-11-10 — documentation architecture — One landing page, two application arcs, checked workshops
Context: The owner found that the repository README and tutorial repeated a
small language tour, while documentation-owned miniature projects taught
features in isolation from the more credible applications under `examples/`.
The nine-chapter tutorial from Decision #167 had become thorough at the API
level, but its organizing examples still made first reading feel like a
catalog. The owner approved a new structure only after reviewing a plan and
required every tutorial statement to follow the implemented compiler, standard
library, checked examples, and executable tests without guessing.

Decision: Give each documentation layer one job. The root README is a concise
product landing page: it establishes the language, runs one real application,
links the application portfolio, states current boundaries, and routes readers
to learning and reference material. `docs/README.md` is the map separating the
course, practical guides, API reference, and implementation records. Reference
pages remain exhaustive by module; the tutorial teaches decisions and mental
models instead of duplicating their catalogs.

Organize the core course around two checked application arcs. Log Audit owns the
first five chapters: development loop, pure transformation, algebraic domain
modeling, typed IO/resource boundaries, and application organization. Release
Radar owns the final four: JSON/domain decoding, requests-style HTTP, bounded
concurrency, and operational configuration/caching/tooling. Preserve existing
chapter paths for incoming links while numbering titles by the reading order.
Every chapter must include a real need, exact source links, a deliberate
failure or diagnostic, a runnable checkpoint, exercises, and a recap.

Add checked-source workshops for Log Audit's manual worker pool, Scry's
parser/interpreter, loopback TCP/UDP framing, strict streams and scoped process
pipes, and the bounded-memory ray tracer. State ownership, chunk/total/retention
bounds, cancellation, determinism, and current runtime limits where they affect
correctness. Use actual applications and golden fixtures as the complete
listings. Retire the five documentation-only tutorial packages and redirect
their integration coverage to canonical Log Audit and hermetic Release Radar,
so teaching source and executed source cannot drift independently.

Consequences: Decision #167's quality requirements remain in force, but this
decision supersedes its documentation-owned project split and feature-oriented
chapter framing. The tutorial can introduce small isolated expressions when
needed, but it never presents them as a second application. Live GitHub access
remains opt-in; all required course validation is hermetic. The README no longer
duplicates the first-project tutorial or a language tour. This is a
documentation and integration-test ownership change only: no language type,
public API, runtime representation, scheduler, timer, global generator,
dependency, or host effect is added. TYPE_REGISTRY.md and LIBRARIES.md remain
unchanged.

## #175 — 2026-11-10 — README scope — Minimal orientation without tutorial duplication
Context: After reviewing the application-led documentation rewrite, the owner
found the root README still contained irrelevant detail. Its Log Audit
walkthrough, application portfolio, CLI/editor summary, current-boundary
catalog, and contributor gates duplicated material that already had deliberate
owners under `docs/`. The owner approved a compact README and required its one
source example not to recur in the tutorial or other learning material.

Decision: Limit the root README to a short statement of what Solveig is, one
small standalone syntax example, source installation, the essential project-run
command, and links to the tutorial and principal documentation indexes. Use a
`Greeting` sum type and pattern-matching renderer only in the README; verify it
against the compiler and formatter and mechanically confirm its identifying
definitions and strings are absent from documentation, examples, tests, and
libraries. Move no tutorial explanation or exhaustive capability/boundary
catalog back into the landing page.

Consequences: Decision #174 still owns the documentation map, two application
arcs, workshops, and canonical test sources, but this decision supersedes its
requirement that the root README run a real application or present the
application portfolio and product boundaries. Readers can understand, install,
and route themselves from the README without encountering a second version of
the course. No language, API, runtime, registry, dependency, or test mechanism
changes; TYPE_REGISTRY.md and LIBRARIES.md remain unchanged.

## #176 — 2026-11-10 — Test architecture — Fast conformance by default, explicit comprehensive tiers
Context: Decisions #134 and #150 preserved complete coverage and improved
sharding, but the default root integration target still mixed 160 compiler,
runtime, host, IDE, tutorial, and application tests. On the current machine the
integration binary took 105.84 seconds, including a deliberate 512-by-512 ray
tracer capacity test that exceeded 60 seconds; the unchanged-tree full command
had a 351.53-second wall baseline. Example applications also remained direct
fixtures for several compiler and IDE properties, making their evolution part
of the ordinary compiler feedback loop.

Decision: Keep one compiler-owned fast gate and explicit comprehensive tiers.
`cargo test` runs `tests/conformance.rs` as the root package's default fast
gate; focused crate work adds `cargo test -p <crate>`, and the complete gate
runs all crate units. The old integration target requires the
`comprehensive-tests` feature. The conformance runner uses small test-owned
golden sources, retains one explicit `Compilation` only to reuse immutable
Prelude/std artifacts, replaces the complete local source for every case,
creates a fresh VM per run, aggregates failures, and separately proves a reused
compilation agrees with a cold one. It covers successful execution, parser,
resolver, kind-checker, type-checker, and verified CLI paths. Examples remain
acceptance consumers and never become the sole coverage of a language rule.

Add a repository-only `xtask` with `fast`, `host`, `ide`, `examples`, `stress`,
and `all` test tiers. `cargo xtask test all` is the mandatory completion gate.
It enables every test feature in one workspace invocation, covering the fast
workspace suite, all comprehensive integration tests, and the full LSP suite
without compiling three feature graphs sequentially. Expensive LSP integration
tests require the `ide-tests` feature; the small semantic-token encoding unit
remains in the default crate gate. Host tests remain hermetic through temporary
paths and loopback services. Stress
keeps VM GC pressure and the 1,000-edit retained-state workload outside normal
feedback. Update STARTER_PROMPT so the complete gate cannot be mistaken for the
fast default.

Consequences: Decisions #134 and #150 continue to govern comprehensive-suite
sharding, isolation, weights, and endurance boundaries, but this decision
supersedes their requirement that every comprehensive integration test run in
the default workspace command. The test corpus owns semantic evidence while
applications own teaching and acceptance. No assertion, fixture, snapshot, or
existing test is removed; the change is test scheduling plus 72 fast
conformance cases and one system smoke. The `xtask` crate has no dependency and
no production crate depends on it. No compiler/VM stored type, public language
API, cache, global state, scheduler, timer, runtime behavior, or external
library changes, so TYPE_REGISTRY.md and LIBRARIES.md remain unchanged.

## #183 — 2026-12-16 — HARDEN-006 — LSP checks use one cancellable off-thread compiler lane
Context: The async-lsp protocol loop runs on a current-thread Tokio runtime,
but its debounced task called synchronous workspace compilation directly. Once
compilation began, aborting the task could not run, document notifications
waited on the same mutable workspace lock, and burst edits could neither cancel
obsolete work nor guarantee bounded compiler jobs. Completed immutable
snapshots already allowed editor requests to avoid mutable compilation, so the
remaining problem was check ownership rather than IDE query logic.

Decision: Keep protocol/document state and mutable compiler state separate.
`ServerState` owns latest open-buffer inputs, diagnostic URI sets, and completed
`WorkspaceSnapshot`s. `CompilerState` solely owns the per-root `Compilation`s.
A debounced revision must acquire one Tokio semaphore permit before creating a
`spawn_blocking` job; therefore one compiler job can run and only the latest
debounced async task can wait. Superseding edits abort that waiter and advance a
monotonic revision. The blocking job observes the revision through
`Compilation::check_cancellable`, which polls before and after the load, parse,
module-order, resolution, coherence, and typecheck boundaries and between
resolved or checked modules. Cancellation returns `CheckStatus::Cancelled`
without installing a partial check result, compilation snapshot, or package
cache. A second revision check remains immediately before snapshot installation
and diagnostic publication. Shutdown and exit also advance the revision.

Consequences: Hover and every other snapshot-backed request remain available
while checking is blocked, and document changes never lock a mutable
`Compilation`. Burst edits retain one active compiler input and one latest
pending task rather than one blocking worker per edit. Incremental package
artifacts remain compiler-lane-owned and survive cancellation; clients keep the
last completed immutable snapshot until a current revision replaces it.
Cancellation is deliberately cooperative: an individual compiler operation
inside one module or phase runs to its next safe boundary rather than being
preempted while its invariants are transient. The implementation adds no
dependency or compiler thread pool; it only enables Tokio's existing `sync`
feature for the one permit. Deterministic tests block compiler entry, prove
request progress and latest-only completion under 32 burst revisions, and prove
a mid-pipeline cancellation can be followed by a successful incrementally
reused check.

## #184 — 2026-12-23 — HARDEN-007 — Layered, bounded adversarial validation
Context: Hand-selected valid programs and two narrow fuzz targets did not
continuously exercise arbitrary parser input, malformed bytecode metadata,
verifier error categories, scheduler state transitions, or cancellation while
the collector was active. Requiring libFuzzer, sanitizers, or Miri in the normal
developer loop would also make correctness depend on a particular toolchain and
platform rather than on a deterministic repository-owned baseline.

Decision: Split adversarial validation into a stable deterministic tier and
scheduled specialist campaigns. Committed, machine-independent corpora exercise
arbitrary bytes through an explicit UTF-8 decoding boundary, accepted source
losslessness, and nesting immediately below, at, and above the parser limit.
Malformed bytecode varies bounded metadata, instructions, match tables, and
pattern depth but stops at `BytecodeProgram::verify`. A second structure-aware
generator begins with valid programs and deterministically reaches every public
`BytecodeErrorKind`. Only the existing checked source-to-bytecode pipeline may
execute a program in the VM.

Use fixed-seed state-model tests for channel FIFO/close behavior and virtual
timer/interruption ordering. Use a gated host request, explicit collection, and
bounded completion wait to prove that cancellation preserves roots and reaps
the request without sleeps or public networking. `cargo xtask test adversarial`
runs these tests normally and under GC stress on stable Rust. Weekly and manual
Linux CI gives each of four libFuzzer targets a 60-second campaign, bounds every
input to five seconds and 8 KiB, runs the VM models under AddressSanitizer on
`x86_64-unknown-linux-gnu`, and runs only the pure syntax library under Miri.
Pull-request CI additionally runs the complete gate, deterministic adversarial
tier, strict format/Clippy checks, stale-snapshot rejection, and RustSec
advisory scanning.

Consequences: Every hardened boundary has a reproducible offline regression
path, while tool-specific undefined-behavior and mutation coverage remains
explicitly platform-bounded and time-bounded. Crashes or useful coverage inputs
can be minimized into the committed corpus instead of relying on a global
random generator. VM host workers, sockets, TLS, and processes are deliberately
outside Miri and remain covered by hermetic runtime tests, GC stress, fuzzing,
and AddressSanitizer. The separate fuzz dependency graph pins the existing
production-compatible `ureq` release so strict linting cannot drift from the
workspace lockfile. No production dependency, stored compiler/VM type, public
language API, scheduler, timer, host effect, or global mutable state changes;
TYPE_REGISTRY.md is unchanged.
