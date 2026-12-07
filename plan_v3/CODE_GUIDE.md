# CODE_GUIDE.md — how Solveig's Rust must be written

Binding for all code. A diff that violates this guide is not done, even if
tests pass. Read alongside ARCHITECTURE.md (*where* code goes) and
LIBRARIES.md (*what* you may depend on).

Sources: Rust API Guidelines, the Rust Design Patterns book (idioms and
anti-patterns), rustc-dev-guide conventions, `std::cell` docs, clippy lint
explanations, and Evan Schwartz, "Your Clippy Config Should Be Stricter"
(2026) for the lint policy in §14.

## 0. The standard to write to

Write as a senior compiler engineer would: **the simplest thing that is
correct, expressed in Rust rather than in C-with-Rust-syntax.**

Concretely, that means using the type system to make invalid states
unrepresentable instead of checking for them; exhaustive `match` instead of
`if`-chains with a fallback; iterators and combinators where they read more
clearly than an index loop; `Option`/`Result` combinators instead of sentinel
values; newtypes instead of bare integers; enums instead of tag fields or
booleans-in-parallel; and `impl Trait`/generics only where a second
instantiation actually exists.

Signs you are writing C in Rust: manual index arithmetic where an iterator
would do; `usize` parameters that should be typed ids; `bool` flags that should
be enums; out-parameters (`&mut Vec<T>` accumulators) where a return value
would do; `if x.is_some() { ...x.unwrap()... }`; parallel `Vec`s that should be
one `Vec` of a struct; and defensive checks for states the types already
exclude.

Signs you are over-engineering: a trait with one implementor; a generic with
one instantiation; a builder for two fields; a wrapper that only forwards;
abstractions introduced "for later". Both failure modes are equally bad. The
target is *plain, direct, typed* code.

"As short as possible" means **fewest moving parts**, not fewest characters. A
ten-line function with one clear path beats a four-line one with a clever fold
nobody can read.

## 1. Naming

- Standard casing. Acronyms are words: `AnfExpr`, `LspServer`, `VmCtx` — never
  `LSPServer`.
- Names say *what*, not *how* or pattern-role. Banned suffixes: `Manager`,
  `Handler`, `Helper`, `Util(s)`, `Impl`, `Data`, `Wrapper`, `Processor`.
  `Info` only where it already exists (`HoleInfo`, `CtorInfo`).
- No `mod utils`/`helpers`/`common`/`misc`, ever. No `legacy_` prefix — if code
  is transitional it gets `TODO(<taskid>):` and a Backlog entry.
- Getters have no `get_` prefix. `get_`/`get_mut` only for container lookups
  returning `Option`.
- Conversions per API-G C-CONV: `as_` (cheap borrow), `to_` (expensive),
  `into_` (consuming).
- Predicates read as questions: `is_mono`, `has_errors`, `contains`.
- Compiler vocabulary is fixed, no synonyms: `resolve`, `check`, `infer`,
  `elaborate`, `lower`, `entail`, `zonk`, `instantiate`, `generalize`,
  `desugar`, `split` (predicate partition). Runtime: `spawn`, `yield`, `park`,
  `wake`, `root`, `trace`, `safe point`, `reduction`.

### 1a. The name/verb consistency rule (mandatory check)

**A type's name says what it is. Its methods are verbs from that type's
domain. If the primary method verb contradicts the type name, one of them is a
lie — stop and work out which.**

This is a real defect that happened: `struct AstLowerer` whose primary method
was `parse_module_surface()`, holding `tokens: Vec<PosToken>`, `events:
Vec<Event>`, `checkpoint`/`restore` backtracking and its own error handling. It
was not a lowerer; it was a second parser wearing a lowerer's name. The name was
the visible symptom of an architectural violation.

Apply the check mechanically before naming anything:

| If the type is a … | its methods are | it must NOT have |
|---|---|---|
| `Parser` | `parse_*` | interning, `Session`, type knowledge |
| `*Lowerer` | `lower_*` | a token cursor, `advance`, `peek`, `checkpoint`, backtracking, event emission |
| `Resolver` | `resolve_*` | type inference, unification |
| `TypeChecker` | `check_*`, `infer_*` | name resolution, parsing |
| `*Emitter` / `*Compiler` (bytecode) | `emit_*`, `compile_*` | type or name knowledge |
| `Scheduler` | `schedule_*`, `step`, `wake_*` | instruction dispatch |

Corollary rules:

- **A lowering pass walks its input structure; it does not re-derive it.** If a
  "lowering" function takes a token stream and reconstructs a tree, it is a
  parser. Lowering takes the tree and descends it by node kind.
- **Backtracking is a parser capability.** `checkpoint`/`restore`/`try_*` in a
  non-parser is a sign you rebuilt a parser.
- **Two functions with the same name in two modules of the same crate**
  (`parser::parse_module_surface` and `lowering::parse_module_surface`) is
  duplicated logic until proven otherwise. Grep for it before finishing:
  `grep -rn "fn <your new function name>" crates/` must return one hit.
- Banned type-name shapes, in addition to §1's suffix list: any name whose verb
  disagrees with its methods; `*Builder` that parses; `*Context` that owns
  passes rather than data.
- Short names in short scopes are good (`ty`, `ctx`, `env`, `lhs`). Long
  descriptive names for fields and public items. Never `data`, `temp`, `res`.

## 2. Module and API shape

- Soft target 400 lines, hard limit 700, excluding `#[cfg(test)]`. Over the
  hard limit the module is doing two things — split by concept.
- Public items first, private support after.
- `pub(crate)` by default; `pub` only for the crate's intended API. No `pub`
  fields on types with invariants.
- Re-export each crate's surface from `lib.rs`.
- Free functions for pure transformations; methods for operations on state. A
  field-less struct with `new()` and methods is a Java-ism.
- No `trait` until two implementors exist. Prefer an enum of known cases to
  `Box<dyn Trait>` — a compiler's and a VM's cases are closed.

## 3. Errors, panics, `Option`/`Result`

- Each error-owning crate has one structured enum, derived with `thiserror`,
  converting to `Diagnostic` at the pass boundary. No `Result<_, String>`, no
  `anyhow`, no `Box<dyn Error>` in signatures.
- **ICEs use the `ice!` macro** from `solveig-base`, never a bare `panic!`.
  `ice!("evar kind recorded at creation")` expands to a panic with an `ICE:`
  prefix and is the single place `clippy::panic` is suppressed. An ICE means
  the compiler has a bug — never that the user wrote something wrong. Anything
  a user can trigger becomes a `Diagnostic` or a `RuntimeError`.
- Do not return `Option`/`Result` when failure is impossible by construction —
  encode the invariant in the type. Do not pre-validate then unwrap; match once
  and bind.
- `?` over `match` for propagation; `let ... else` for guards.

## 4. Ownership, borrowing, lifetimes

**Solveig uses owned data plus integer ids into tables, not reference-linked
structures.** That is deliberate and is why the codebase has almost no lifetime
parameters. Keep it that way.

- **No named lifetime parameters on stored types.** Lifetimes are permitted
  only on short-lived *views*: display adapters, iterators, borrowed contexts
  passed into one call. If a lifetime would propagate through more than two
  type definitions, use ids.
- **Ids are newtypes** (`la-arena`'s `Idx<T>` where it fits), never bare
  integers in signatures. **Never encode data in id bits** — that was the
  `TyVarId` bug Phase G fixed. Associated data lives in a side table.
- **Clone discipline.** Cloning `Copy` types is free. Cloning a `Ty`, `Vec`,
  `String`, or map is a real cost and must be justifiable in one sentence.
  Never add `.clone()` to silence the borrow checker without first trying to
  restructure: borrow earlier, split the struct into independently borrowable
  pieces, or use an index. **Specific standing target:** `TypeCheckEnv` is
  currently deep-cloned per definition (nine collections, ~95 clones in
  `check.rs`); new code must not add to that pattern, and task R6 removes it.
- Inputs take `&str`, `&[T]`, `&T` — not `&String`, `&Vec<T>`. `impl
  Into<String>` only when the function stores it.
- Return `impl Iterator` when callers just iterate; `collect` at the point of
  storage.
- No allocation on the interpreter's fast path or the subtyping hot path.

## 5. Smart pointers

- **`Box`** — the default for recursive types. Use freely.
- **`Rc`** — only in the lowering IRs, where it already shares subtrees. Not in
  the surface AST, core AST, checker, resolver, driver, IDE layer, or VM. If
  you want shared ownership somewhere new, that is a signal to use an id into a
  table; say so in DECISIONS.md rather than reaching for `Rc`.
- **`Arc`, `Weak`** — banned. The compiler is single-threaded; the VM is
  single-OS-thread. The LSP achieves concurrency with a snapshot at the driver
  boundary, not by sharing compiler data structures.
- **Arenas** — `la-arena` for node/table storage. `Box::leak`, `mem::forget`
  and `ManuallyDrop` are banned (`mem_forget` is a lint).

## 6. Interior mutability and shared state

Default is inherited mutability. Interior mutability is permitted in exactly
three places:

1. **`Session`** — interner, source map, diagnostic sink behind `RefCell`, so
   passes take `&Session`.
2. **`Compilation`** — `RefCell` for cached artifacts behind an `&self` API.
3. **`Cell<T>` for `Copy` counters/caches** where the alternative is threading
   `&mut` through otherwise-immutable code. Each use needs a one-line reason.

Banned: `static mut`, `OnceLock`/`LazyLock`/`OnceCell` holding compiler or VM
state, `thread_local!` for it, `Mutex`/`RwLock` in compiler crates. Constant
`static`s of immutable data are fine. When you add a `RefCell`, state in a
comment why re-entrant borrowing is impossible — a double borrow is a latent
panic.

## 7. Avoiding duplicate types and duplicate logic

- **One type per concept per pipeline stage.** A new type is justified only by
  an invariant its neighbour lacks. `IRExpr` vs `CCExpr` is justified
  (pre/post closure conversion). `IRPattern`/`CCPattern`/`BytePattern` was not.
- **Consult TYPE_REGISTRY.md before defining any struct or enum**, and add a
  row in the same commit if you add one, stating the distinguishing invariant.
- **One implementation per algorithm.** Standing example: kind unification was
  hand-written three times (`data_kind_infer`, `signature_infer`,
  `class_kind_infer`) with independent `unify`/`occurs`/`bind_meta`. If you are
  about to write a second `unify`, a second position lookup, a second SCC
  helper, or a second "what is at this offset" path — stop.
- No "v2"/"New*" types beside existing ones to avoid touching call sites.
- Type aliases that only rename (`type TypeExpr = Ty`) are duplication; delete.
- Writing `fn a_to_b` between near-identical types is a smell: ask whether they
  should be one type.

## 8. Type-driven design

- Newtype everything with meaning. Make invalid states unrepresentable rather
  than checked. Two adjacent `bool` parameters is a bug factory — use an enum
  (`InvokeMode` is the house example).
- Exhaustive `match` without `_ =>` on our own enums (`Ty`, `Instr`,
  `TermExpr`, `SyntaxKind`, `IoAction`, `ProcStatus`). When a variant is added
  the compiler must point at every site needing thought. `_` only over open
  sets.
- Derive minimally: `Debug` widely; `Clone/Copy/PartialEq/Eq/Hash/Ord/Default`
  only when used. Note `Literal` deliberately omits `Eq`/`Hash` because of the
  `f64` — keep it that way and compare float patterns via `to_bits`.
- Implement std traits where they exist. `Default` only when a no-argument
  default is genuinely meaningful — never one that fabricates a placeholder
  file id or name.

## 9. Expression style

- Iterator chains when they clarify; index loops when indices are the point.
  Past ~4 combinators, or with a stateful closure, use a `for`.
- No trailing `return`; early `return`/`continue` for guards is good.
- `matches!`, `map_or`, `unwrap_or_else`, `ok_or_else` where they shorten
  honestly. `and_then` at most two deep.
- Shadowing for staged values (`let ty = ctx.apply(&ty);`) beats `ty2`.
- Inline format captures: `format!("{name}: {ty}")`.
- No magic numbers: named consts with a comment giving the value's source.

## 10. Comments and docs

- Comments explain **why**, never narrate **what**. Banned: `// Create a new
  vector`, step-numbering, section banners, and any comment restating the next
  line.
- No emoji, no exclamation marks, no "Note that", no "It's important to", no
  "simply/just/easily".
- Required: theory citations at algorithm implementations (`// DK 2013, Fig. 10,
  InstLArr`), `// SAFETY:` on every `unsafe` block, a stated invariant at every
  `ice!`, and a module-level `//!` header (2–5 factual lines) on every module
  ≥100 lines saying what it owns and where it sits in the pipeline.
- Doc comments on public items of library crates: one sentence, third person,
  no boilerplate `# Arguments` restating the signature.
- Never leave commented-out code. `TODO(<taskid>):` only with a Backlog entry.

## 11. LLM-smell blacklist — audit every diff against this

- Defensive checks for impossible conditions; re-validating type-enforced
  invariants.
- Wrapper functions that only forward; single-use "helpers" with no clarity
  gain.
- Over-abstraction: traits with one impl, generics with one instantiation,
  `dyn` where an enum fits, config structs for two parameters.
- Speculative code: unused parameters "for the future", `#[expect(dead_code)]`
  to keep unused items, exhaustive derive lists, `pub` on internals.
- Symmetric bloat: `from_x`/`to_x`/`as_x` trios when one direction is used;
  `_mut` twins nobody calls.
- Parallel type hierarchies or a second implementation of an existing algorithm
  (§7).
- Error-message theater: multi-sentence panics with headers and dashes.
- Test smells: asserting only "no panic"; recomputing the expectation with the
  implementation's own logic; giant tests covering unrelated behaviour; sleeps
  for synchronisation.
- Churn noise: reformatting or renaming code the task did not touch.
- Comment tics from §10.
- **Putting code in the crate where the caller happens to live** rather than
  where ARCHITECTURE.md says it belongs.

## 12. Performance

- Correct first, fast second — but no knowingly quadratic code on user-sized
  input, and no linear scans where a table lookup exists.
- Hot paths: `dispatch` (VM) and subtyping/instantiation (checker). No
  allocation, no formatting, no hash lookups there.
- Add `const { assert!(size_of::<Value>() <= 16) }`-style size assertions on
  `Value` and `Instr`. A silent size regression on a VM's hot type is a real
  performance loss.
- `unsafe` is confined to `solveig-vm`, needs a `// SAFETY:` proof and a
  measured justification in DECISIONS.md. The `debug_assert`-guarded
  `get_unchecked` in `Heap::get` is the accepted ceiling. No new `unsafe` for
  concurrency.
- Optimise only with a benchmark or profile. Phase O's O1 numbers are the
  reference.

## 13. Determinism

- Never iterate a `HashMap`/`HashSet` to produce user-visible output,
  diagnostic ordering, bytecode layout or golden-tested text. Use `BTreeMap`,
  `IndexMap`, or collect-and-sort.
- Module check order, SCC condensation order and binding-group order must be
  deterministic and tie-broken explicitly.
- Concurrency tests use the scheduler's deterministic mode and virtual time; no
  real sleeps, no wall-clock assertions, no network.

## 14. Lints, formatting, tooling

`rustfmt` defaults, enforced with `cargo fmt --check`. `#[rustfmt::skip]` only
for aligned tables, with a reason.

Clippy runs as `cargo clippy --workspace --all-targets -- -D warnings`. The
workspace config below is deliberately strict: the point is to make a coding
agent stop and think rather than reach for a footgun. **Every new crate must
add `lints.workspace = true`** — workspace lints are not inherited
automatically, and a crate that forgets it is silently unlinted.

```toml
# workspace Cargo.toml
[workspace.lints.clippy]
# Don't panic
string_slice = "warn"
indexing_slicing = "warn"
unwrap_used = "warn"
panic = "warn"
todo = "warn"
unimplemented = "warn"
unreachable = "warn"
get_unwrap = "warn"
unwrap_in_result = "warn"
panic_in_result_fn = "warn"

# Don't fail silently
let_underscore_must_use = "warn"
unused_result_ok = "warn"
map_err_ignore = "warn"
assertions_on_result_states = "warn"

# Memory
mem_forget = "warn"
undocumented_unsafe_blocks = "warn"
multiple_unsafe_ops_per_block = "warn"
unnecessary_safety_doc = "warn"
unnecessary_safety_comment = "warn"

# Numbers
float_cmp = "warn"
float_cmp_const = "warn"
lossy_float_literal = "warn"
cast_sign_loss = "warn"
cast_possible_truncation = "warn"
invalid_upcast_comparisons = "warn"

# Easy to avoid
rc_mutex = "warn"
debug_assert_with_mut_call = "warn"
iter_not_returning_iterator = "warn"
expl_impl_clone_on_copy = "warn"
infallible_try_from = "warn"
dbg_macro = "warn"

# Don't allow your way around the above
allow_attributes = "warn"
allow_attributes_without_reason = "warn"

# Style/perf carried over from v2
needless_pass_by_value = "warn"
redundant_clone = "warn"
inefficient_to_string = "warn"
cloned_instead_of_copied = "warn"
explicit_iter_loop = "warn"
semicolon_if_nothing_returned = "warn"
uninlined_format_args = "warn"
items_after_statements = "warn"
match_same_arms = "warn"
map_unwrap_or = "warn"
```

```toml
# workspace clippy.toml
allow-indexing-slicing-in-tests = true
allow-panic-in-tests = true
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-dbg-in-tests = true
```

Notes on living with this config:

- **`panic`/`unreachable` vs the ICE convention.** The `ice!` macro is the
  single suppression point: it carries `#[expect(clippy::panic, reason = "ICE
  reporting is centralised here")]`. Everywhere else, `panic!` is a lint
  failure. This is the intended effect — it makes ICEs greppable and forces a
  deliberate choice.
- **`indexing_slicing` will fire a lot** on arena and stack access. The fix is
  not blanket suppression: give arenas typed accessors that bounds-check once
  and `ice!` on failure (`tree.node(id)` already does this), and use `.get()`
  plus a real error elsewhere. The VM's `debug_assert`-guarded `get_unchecked`
  keeps its documented `#[expect]`.
- **`expect_used` is deliberately NOT enabled.** The `ice!` message already
  documents the invariant, and enabling it would duplicate that rationale in an
  `#[expect]` at every site.
- **`arithmetic_side_effects` is deliberately NOT enabled** — roughly 85%
  noise by the source article's estimate. Overflow in specific spots (VM
  arithmetic builtins) is handled explicitly instead.
- **Every suppression is `#[expect(..., reason = "...")]`**, never `#[allow]`,
  and the reason must say why the pattern is correct here — not that the lint
  is inconvenient.

Dependency policy: LIBRARIES.md is authoritative. Approved crates may be added
in the named crate/phase with a one-line DECISIONS entry; anything else needs
owner approval.

## 15. Test code style

- Names state the property: `subsumes_rank2_constrained_argument`, not
  `test_case_3`. Arrange–act–assert separated by blank lines, no section
  comments.
- Table-driven tests put the table at the top and print which row failed.
- Golden/snapshot tests compare whole outputs, never substrings. Use `insta`.
- Helpers live in `#[cfg(test)] mod support` or `tests/common/`, named for what
  they build. Fixtures build real `Session`/`Names` state, never fabricated ids.
- Fixtures are the smallest program exhibiting the behaviour, with a one-line
  comment naming it.
- A test that would still pass if the feature were deleted is not a test.
