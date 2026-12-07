# CODE_GUIDE.md — How Solveig's Rust must be written

Binding for all code written from v2 onward. Phase G retrofits existing code to
it; after Phase G, a diff that violates this guide is not done, even if tests
pass. Two goals: (1) idiomatic, performant, elegant Rust; (2) code that reads
like one careful human wrote it — no LLM tics.

Grounding sources, in priority order: Rust API Guidelines
(`rust-lang.github.io/api-guidelines`), the Rust Design Patterns book
(`rust-unofficial.github.io/patterns` — idioms *and* anti-patterns),
rustc-dev-guide conventions (Solveig's Session/Symbol/SourceMap deliberately
mirror rustc's), the std library's own API style, `std::cell` documentation for
interior mutability, and clippy's lint explanations.

---

## 1. Naming

- Standard casing. Acronyms are words: `AnfExpr`, `LspServer`, `VmCtx` — never
  `ANFExpr`, `LSPServer`.
- Names say *what*, not *how* or *pattern-role*. Banned suffixes: `Manager`,
  `Handler`, `Helper`, `Util(s)`, `Impl`, `Data`, `Info` (except pre-existing
  `HoleInfo`/`CtorInfo`), `Wrapper`, `Processor`.
- No `mod utils`, `helpers`, `common`, `misc`. Every module is named for its
  domain concept. (`base/src/utils/` dies in G7.)
- No `legacy_` prefix on anything. If code is transitional, it gets a task ID
  in a `TODO(G1):` comment and a Backlog entry, not a permanent name.
- Getters have no `get_` prefix (`session.str(sym)`, `program.chunk(id)`);
  `get_`/`get_mut` only for container lookups returning `Option`.
- Conversions per API-G C-CONV: `as_` (cheap borrow), `to_` (expensive),
  `into_` (consuming). `iter`/`iter_mut`/`into_iter` for iteration.
- Predicates read as questions: `is_mono`, `has_errors`, `contains`.
- Compiler vocabulary is fixed; use these and no synonyms: `resolve` (names),
  `check` (types), `infer` (synthesis), `elaborate` (produce core), `lower`
  (produce IR), `entail` (predicates), `zonk`, `instantiate`, `generalize`,
  `desugar`. Runtime vocabulary: `spawn`, `yield`, `park`/`block`, `wake`,
  `steal`, `safe point`, `root`, `trace`, `capability`, `reduction`.
- Short names in short scopes are good: `ty`, `ctx`, `env`, `sym`, `sp`,
  `lhs`/`rhs`. Long descriptive names for fields and public items. Never
  `data`, `result_value`, `temp`, `my_*`.

## 2. Module and API shape

- Files under ~500 lines as a soft target, ~700 as a hard one. Split by
  concept, not by size. Public types and functions first, private support
  after.
- Visibility minimal: `pub(crate)` by default, `pub` only for the crate's
  intended API. No `pub` fields on types with invariants.
- Re-export each crate's surface from `lib.rs` so consumers write
  `solveig_check::TypeChecker`.
- Free functions for pure transformations; methods for operations on a type's
  state. A field-less struct with a `new()` and methods is a Java-ism.
- No `trait` until there are two implementations or a real abstraction
  boundary. Concrete types beat generic ones. Prefer an enum of known cases to
  `Box<dyn Trait>` — a compiler's and a VM's cases are closed.
- Builders only for genuinely optional-heavy construction.

## 3. Errors, panics, Option/Result

- Concrete error enums per crate (`ResolveError`, `KindError`, `DriverError`,
  `RuntimeError`) converting into `Diagnostic` where user-facing. **No
  `anyhow`**, no `Box<dyn Error>` in signatures, no `Result<_, String>`.
  `thiserror` is permitted for `Display` derivation; pick one approach per
  crate and stay consistent.
- Panic policy (invariant I2): `panic!`/`unwrap`/`expect` only for internal
  invariants, message starting `ICE:` and stating the invariant. In tests,
  `unwrap` is fine and preferred over `?` noise.
- Don't return `Option`/`Result` "to be safe" when failure is impossible by
  construction — encode the invariant in the type instead. Don't pre-validate
  and then unwrap; match once and bind.
- `?` over `match` for propagation; `let ... else` for guards.

## 4. Ownership, borrowing, lifetimes

This is the section most likely to be violated by accident. The overarching
rule: **Solveig's compiler and VM use owned data plus integer IDs into tables,
not reference-linked structures.** That is a deliberate architecture, and it is
why the codebase has almost no lifetime parameters. Keep it that way.

- **No named lifetime parameters on stored types.** Structs that live in the
  pipeline (AST nodes, IRs, tables, VM state) own their data or reference it by
  ID. `struct Foo<'a> { … }` is allowed only for short-lived *views* — display
  adapters (`PrettyTables<'a>`), iterators, borrowed contexts passed into one
  call and dropped. If a lifetime would have to propagate through more than
  two type definitions, the design is wrong: use IDs.
- **IDs are newtypes over `u32`/`u16`, never bare integers in signatures.**
  `fn chunk(&self, id: ChunkId)`, not `fn chunk(&self, id: usize)`. IDs must be
  opaque: **never encode data in the bits of an ID** (this is exactly what
  `TyVarId` did wrong — see G2). If an ID needs an associated name, that is a
  side table, not a bit-packing scheme.
- **Clone discipline.** Cloning `Copy` types (`Symbol`, IDs, `Span`, `Value`)
  is free. Cloning a `Ty`, `Vec`, `String`, or map is a real cost and must be
  justifiable in one sentence. Never add `.clone()` to silence the borrow
  checker without first trying to restructure the borrow (take `&` earlier,
  split the struct, use an index instead of a reference, or scope the borrow
  with a block).
- **Function inputs**: `&str`, `&[T]`, `&T` — not `&String`, `&Vec<T>`. Take
  `impl Into<String>` only when the function stores it.
- Return `impl Iterator<Item = _>` when callers just iterate; `collect` only at
  the point of storage.
- Don't allocate in loops what can be allocated once outside; the VM's
  `binding_buffer` reuse is the house style. `Vec::with_capacity` when the size
  is known.
- `Vec::with_capacity` and preallocation in hot VM paths; no allocation at all
  on the interpreter's fast path.

## 5. Smart pointers: `Box`, `Rc`, `Arc`, and arenas

- **`Box`** — the default for recursive types (`Ty::TyArr(Box<Ty>, Box<Ty>)`,
  `TermExpr::App(Box<…>, Box<…>)`). Unremarkable, use freely for tree shapes.
  Do not box a type just to make a struct smaller without measuring.
- **`Rc`** — permitted **only** in the lowering IRs (`IRExpr`, `CCExpr`), where
  it already exists to share subtrees cheaply. Do not introduce `Rc` into the
  surface AST, the core AST, the checker, the resolver, the driver, or the VM.
  If you want shared ownership somewhere new, that is a signal to use an ID
  into a table instead — say so in DECISIONS.md rather than reaching for `Rc`.
- **`Arc`** — **banned outside the VM's runtime-shared structures** introduced
  in Phase K (heap block pool, IO completion queue, capability handles), and
  only where a benchmark or a genuine cross-thread requirement demands it. The
  compiler is single-threaded; the LSP achieves concurrency at the driver
  boundary (one lock around one `Compilation`), not by making compiler data
  structures shared.
- **`Weak`** — banned. If you need one, the ownership graph is wrong; discuss
  it first.
- **Arenas / flattened pools** — the direction of travel, not a hard rule.
  `PayloadStore`/`ByteStore` and the block-structured heap of Phase K are this
  pattern. If a future task proposes flattening `Ty` or the IRs into a pool
  (`TyPool` + `TyId`), that requires a profiling justification and an owner
  decision; it is not to be done opportunistically.
- Never `Box::leak` (G4 removes the existing one). Never `mem::forget`.
  `ManuallyDrop` requires an owner decision.

## 6. Interior mutability and shared state

Default is inherited mutability: `&mut` where you mutate. Interior mutability
is a deliberate exception, permitted in exactly these places:

1. **`Session`** — the interner, source map, and diagnostic sink use `RefCell`
   so passes can take `&Session` and still intern and report. This is the
   single sanctioned compiler-wide use.
2. **`Compilation`'s retained artifacts** — `RefCell` is acceptable for cached
   state behind an `&self` API.
3. **`Cell<T>` for plain `Copy` counters and caches** where the alternative is
   threading `&mut` through code that has no other reason to be mutable. Each
   use needs a one-line comment justifying it.

Everything else is banned:

- **No `static mut`, no `OnceLock`/`LazyLock`/`OnceCell` globals, no
  `thread_local!` holding compiler or VM state.** The `legacy_*` registries
  are exactly this anti-pattern and G1 deletes them. Global mutable state
  breaks the LSP (unbounded growth, cross-document contamination), breaks
  parallel test execution, and makes the VM's shared-state audit impossible.
  Genuinely constant `static`s (`const`/`static` tables of immutable data) are
  fine.
- **No `Mutex`/`RwLock` in compiler crates.** In the VM, locks appear only for
  the structures listed in Phase K's shared-state table, each with a documented
  protocol.
- A `RefCell` that can be borrowed twice on one call path is a latent panic.
  When you add one, state in a comment why re-entrancy is impossible.
- Prefer passing `&mut` explicitly over adding a cell. If threading `&mut`
  is painful, the usual cause is a struct that should be split into
  independently borrowable pieces.

## 7. Avoiding duplicate types

Compilers legitimately have similar-looking types at different stages — that is
not duplication. Duplication is two types with the *same* invariants.

- **The rule: one type per concept per pipeline stage.** A new type is
  justified only if it has an invariant its neighbour lacks. `IRExpr` vs
  `CCExpr` is justified (pre/post closure conversion). `IRPattern` vs
  `CCPattern` vs `BytePattern` was not — identical shape, identical methods,
  three copies (G6 unifies them).
- **Before defining any new `struct` or `enum`, consult `TYPE_REGISTRY.md`.**
  If a type for that concept exists at that stage, use it. If you believe a new
  one is needed, add a registry row stating the distinguishing invariant in the
  same commit. A registry entry that cannot articulate an invariant is a
  refactor waiting to happen — do the refactor instead.
- Do not create a "v2" or "New*" type alongside an existing one to avoid
  touching call sites. Migrate the existing type.
- Type aliases that rename a type without adding meaning (`type TypeExpr = Ty`)
  are duplication of a different kind: pick one name and delete the alias.
- Conversion functions between near-identical types are a smell: if you are
  writing `fn ir_pattern_to_cc_pattern`, ask whether the two types should be
  one.

## 8. Type-driven design

- Newtype everything with meaning. Make invalid states unrepresentable rather
  than checked. Two `bool` parameters in a row is a bug factory — use a
  two-variant enum (the VM's `InvokeMode` is the house example).
- Exhaustive `match` without `_ =>` on our own enums (`Ty`, `Instr`,
  `TermExpr`, `IoAction`, `ProcStatus`): when a variant is added, the compiler
  must point at every site that needs thought. `_` arms only over genuinely
  open sets.
- Derive minimally: `Debug` widely; `Clone/Copy/PartialEq/Eq/Hash/Ord/Default`
  only when used. Speculative derives are an LLM tell and can hide accidentally
  expensive comparisons.
- Implement std traits where they exist (`Display` via a context-carrying
  wrapper for interned types, `From`/`TryFrom`, `IntoIterator`). `Default` only
  when a no-argument default is genuinely meaningful — never a `Default` that
  fabricates a placeholder file id or name.

## 9. Expression style

- Iterator chains when they clarify; index loops when indices are the point.
  A chain past ~4 combinators, or with a stateful closure, should be a `for`.
- No `return` at the end of a function; early `return`/`continue` for guards is
  good.
- `matches!`, `map_or`, `unwrap_or_else`, `ok_or_else` where they shorten
  honestly. `and_then` chains at most two deep.
- Shadowing for staged values (`let ty = ctx.apply(&ty);`) beats `ty2`.
- Inline format captures: `format!("{name}: {ty}")`.
- No magic numbers: named consts with a comment giving the value's source
  (`const GC_INITIAL_THRESHOLD: usize = 32_768; // ~1 MiB of objects`).

## 10. Comments and docs

The most recognizable LLM tell. Rules:

- Comments explain **why**, never narrate **what**. Banned: `// Create a new
  vector`, `// Loop over the arms`, `// Return the result`, step-numbering
  (`// Step 1:`), section banners (`// ==== HELPERS ====`), and any comment
  restating the next line.
- No emoji, no exclamation marks, no "Note that", no "It's important to", no
  "simply/just/easily", no apologies.
- Required comments: theory citations at algorithm implementations
  (`// DK 2013, Fig. 10, InstLArr`), invariant statements at `unsafe` and
  `ICE:` sites, `// SAFETY:` on every `unsafe` block, and a module-level `//!`
  header (2–5 factual lines) on every module ≥100 lines saying what it owns and
  where it sits in the pipeline.
- Doc comments on public items of library crates: one sentence, third person,
  no boilerplate `# Arguments`/`# Returns` restating the signature. `# Panics`
  only if it can.
- Never leave commented-out code. `TODO(taskid):` only with a Backlog entry.

## 11. LLM-smell blacklist — audit every diff against this

Reject a diff containing any of these unless explicitly justified:

- Defensive checks for impossible conditions; re-validating an invariant the
  type already enforces.
- Wrapper functions that only forward; single-use "helpers" extracted for no
  reuse or clarity gain.
- Over-abstraction: traits with one impl, generics with one instantiation,
  `dyn` where an enum fits, config structs for two parameters.
- Speculative code: unused parameters "for the future",
  `#[allow(dead_code)]` to keep unused items, feature flags nothing reads,
  exhaustive derive lists, `pub` on internals.
- Symmetric bloat: `from_x/to_x/as_x` trios when one direction is used; `_mut`
  twins nobody calls.
- Parallel type hierarchies (see §7).
- Error-message theater: multi-sentence panics with dashes and headers.
- Test smells: tests asserting only "no panic"; tests that recompute the
  expectation with the implementation's own logic; giant tests covering
  unrelated behaviors; sleeps for synchronization.
- Churn noise: reformatting or renaming code the task didn't touch.
- Comment tics from §10.

## 12. Performance

- Correct first, fast second — but no knowingly quadratic code on user-sized
  input, and no linear scans where a table lookup exists.
- The checker's hot loop is subtyping/instantiation: no `String` formatting and
  no allocation on the common path.
- The VM's hot loop is `dispatch`: no allocation, no `HashMap` lookups, no
  formatting. `#[inline]` on tiny hot functions.
- `unsafe` is confined to `solveig-vm`, requires a `// SAFETY:` proof, and
  requires a measured justification recorded in DECISIONS.md. The existing
  `debug_assert!`-guarded `get_unchecked` in `Heap::get` is the accepted
  ceiling. **No new `unsafe` for concurrency** — Phase K uses safe
  synchronization primitives.
- Optimize only with a benchmark or profile; `--profile samply` exists.
  Phase K's K0 benchmarks are the reference numbers.

## 13. Determinism

A compiler must be deterministic, and a concurrent VM must be testable.

- Never iterate a `HashMap`/`HashSet` to produce user-visible output,
  diagnostics ordering, bytecode layout, or golden-tested text. Use `BTreeMap`,
  or collect and sort explicitly.
- `FxHashMap` for internal hot-path lookups; `BTreeMap` where order escapes.
- Concurrency tests run in the scheduler's deterministic mode; no wall-clock
  assertions and no real sleeps (invariant I9); timers use virtual time.

## 14. Tooling contract

- `rustfmt` defaults, enforced (`cargo fmt --check`). `#[rustfmt::skip]` only
  for aligned tables, with a reason.
- Clippy clean at default level plus this set, configured in
  `[workspace.lints.clippy]`: `needless_pass_by_value`, `redundant_clone`,
  `inefficient_to_string`, `cloned_instead_of_copied`, `explicit_iter_loop`,
  `semicolon_if_nothing_returned`, `uninlined_format_args`,
  `items_after_statements`, `match_same_arms`, `map_unwrap_or`.
  `#[allow]` only with a same-line one-sentence reason.
- Dependency policy: additions require a DECISIONS.md entry and, for anything
  not listed here, owner approval. Pre-approved: `rustc-hash`, `logos`,
  `ariadne` (report crate only), `clap` (CLI only), `tower-lsp` +
  `lsp-types` + `tokio` (LSP crate only), `thiserror` (optional).
  Explicitly NOT approved without asking: `anyhow`, `eyre`, `itertools`,
  `derive_more`, `rayon`, `crossbeam`, `parking_lot`, `mio`, `criterion`.
  (`crossbeam`/`mio` are plausible for Phases K/L — ask when you get there,
  with the specific need.)
- Edition 2024 everywhere.

## 15. Test code style

- Test names state the property: `subsumes_rank2_constrained_argument`, not
  `test_case_3`. Arrange–act–assert separated by blank lines, no section
  comments.
- Table-driven tests put the table at the top and print which row failed.
- Golden tests compare whole files, never substrings.
- Test helpers live in `#[cfg(test)] mod support` or `tests/common/`, named for
  what they build. After G1, test fixtures build real `Session`/`Names` state
  rather than minting IDs from strings.
- Fixtures are the smallest program exhibiting the behavior, with a one-line
  comment naming it.
