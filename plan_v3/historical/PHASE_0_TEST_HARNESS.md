# Phase 0 — Lock in behavior with a test harness (before touching anything)

Goal: make the current behavior of the compiler executable as a regression
suite, so every later phase can prove it changed nothing (or changed exactly
what it intended). Nothing in this phase modifies compiler behavior.

Context to read first: `src/compile.rs` (`compile_and_run_project`),
`src/project.rs` (project loading), `example_project/`.

## Tasks

### 0.1 Workspace hygiene (safe, mechanical)
- Add `surface` and `base` to `[workspace] members`; unify `edition = "2024"`
  across all crates (fix any breakage that surfaces; expect little).
- Delete dead code: `syntax/src/context.rs` (references nonexistent
  `core::core_type`), remove `pub mod test_inference;` and delete
  `syntax/src/test_inference.rs` (fully commented out; its ideas are
  resurrected properly in 0.4).
- Remove `chumsky` from `surface`: define
  `pub struct Span { start: u32, end: u32 }` (or keep `Range<usize>` for now —
  minimal change; the real span type arrives in Phase A) and replace
  `chumsky::span::SimpleSpan` uses. Remove chumsky/slab/petgraph from root
  `[dependencies]` if unused there.
- Add `.gitignore` entries and delete committed artifacts: `bytecode.txt`,
  `profile.json.gz`, `**/.DS_Store`.
- Acceptance: `cargo build` succeeds; `cargo run -- --project-root
  example_project` produces the same stdout as before (capture it first!).

### 0.2 Library entry point for tests
- Expose a function in the root crate (temporary home; moves to
  solveig-driver in Phase A):
  `pub fn run_project_capture(root: &Path, entry: &str) -> Result<String, String>`
  which returns the program's printed result as a `String` instead of printing.
  `main.rs` calls it and prints. This requires making the VM result rendering
  return a string (it already does — `result.display()`); just plumb it.
- Acceptance: CLI behavior unchanged; the function is callable from
  integration tests.

### 0.3 Golden end-to-end suite (highest value; guard forever)
- Create `tests/golden/` in the root crate with a harness
  (`tests/golden_runner.rs`) that, for each subdirectory under
  `tests/golden/run/<name>/` containing a Solveig project (a `src/` with
  `main.sv`), runs `run_project_capture` and compares stdout to
  `expected.txt`. Support `UPDATE_GOLDEN=1` env var to regenerate.
- Seed it by turning `example_project` into golden cases. Split the current
  mega-main into separate cases so failures localize:
  `nqueens`, `sudoku`, `binary_tree`, `brainfuck`, `quicksort`, `mergesort`,
  `knapsack`, `treemap`, `stress_one`, `stress_two`, `tc_classes`,
  `tc_superclass`, `tc_import`, `tc_cool`, plus a `smoke_arith` case
  (arithmetic, if/case, let, lists) and `smoke_hrt` (a rank-2 annotation that
  currently checks, e.g. applying `(forall a. a -> a)`-typed argument at two
  types). Each case's `main` must *print* something deterministic (the value
  of the computation), not discard results.
- Keep `example_project/` as-is too (it's the demo), but the suite is the
  source of truth.
- Acceptance: `cargo test` runs all cases green; deliberately breaking one
  case (edit then revert) shows a readable diff.

### 0.4 Golden diagnostics suite
- `tests/golden/diag/<name>/` each with a small broken project and
  `expected.txt` holding the rendered diagnostics with ANSI colors stripped
  (add a `strip_ansi` helper; ariadne output must be captured to a buffer —
  add a `render_to_string` path where needed, or set ariadne's config to
  no-color for tests).
- Seed cases covering every currently-reachable error family:
  parse error; unbound variable (TC0001); unknown constructor (TC0002/3);
  type mismatch (TC0005); non-function application (TC0009); ill-formed
  annotation (TC0011); unsatisfied constraint (TC0013); overlapping instances
  (TC0014); instance method mismatch (TC0015); non-exhaustive match (TC0016);
  cyclic imports; missing entry file. Where the current behavior is a `panic!`
  (e.g. ambiguous import), write the case, mark it `#[ignore = "panics today,
  fixed in Phase A"]`, and note it in PROGRESS.md backlog — the case becomes
  live when Phase A lands.
- Acceptance: suite green; expected files reviewed by eye for sanity.

### 0.5 Checker API-level golden types
- Integration test that, for a fixture module, resolves+checks it and asserts
  the pretty-printed scheme of named top-level defs. Seed with ~15 assertions:
  `map`, `foldr`, `compose`-style locals, a rank-2 example, a constrained
  function (`notEq : ∀a. Eq a => a -> a -> Bool`), an instance-heavy example,
  and one exercising superclass entailment (uses `less` via `Ord`).
  This pins the *inference results*, not just runtime behavior.
- Acceptance: green; assertions readable.

### 0.6 Exhaustiveness unit tests
- In `syntax` (today's crate), table-driven tests for `check_case`:
  Bool complete/incomplete; Maybe with nested Just patterns; List with cons
  depth 2 missing `[x]`; Int literals requiring wildcard; Pair of Bools with
  3 of 4 covered (check witness text); wildcard-first (all covered).
- Acceptance: green; witnesses asserted as strings.

### 0.7 VM micro-tests
- Tests in `runtime`: tail recursion to depth 5_000_000 runs in bounded stack
  (a self-recursive countdown via the pipeline or hand-built CCProgram);
  partial application (apply 2 of 3 args, then 1); GC survival (build a list
  exceeding the 32_768 alloc GC threshold, then fold it); global thunk
  evaluation order.
- Easiest route: drive these through tiny golden `run/` cases instead of
  hand-building CCPrograms where possible; hand-build only what source can't
  express.
- Acceptance: green; the tail-call test fails if `TailCall*` is replaced by
  `Call*` (verify once by temporary sabotage, then revert).

## Exit criteria
- All suites green on unmodified compiler behavior.
- `PROGRESS.md` Phase 0 checked; a `DECISIONS.md` entry lists any behaviors
  discovered during harness-building that looked like latent bugs (do NOT fix
  them; log them).
