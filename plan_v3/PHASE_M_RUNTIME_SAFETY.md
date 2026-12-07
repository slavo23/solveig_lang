# Phase M — Runtime safety fix and Phase G leftovers

Hard gate before Phase H. Small phase, two or three sessions. It fixes a live
bug that any long-running IO program hits, and it establishes the GC root
discipline that every later phase depends on.

Behavior-preserving: golden run output byte-identical throughout.

Required reading: SOLVEIG_REVIEW_2.md §4.1; THEORY.md §Runtime.

---

## M1 Phase G leftovers

Small cleanups the G exit audit missed. One commit each.

- Split the three files still over the ~700-line target that have no test
  module accounting for it: `crates/solveig-vm/src/bytecode.rs` (927),
  `crates/solveig-check/src/inference/type_infer/constraints.rs` (873),
  `crates/solveig-driver/src/compile/pipeline.rs` (852). `core_lint.rs` (1049)
  is fine — its tests start at line 824.
- Replace the last `Result<Kind, String>` in
  `crates/solveig-check/src/inference/inference_ctx.rs:224` with a typed error.
- **Do NOT delete `src/main.rs`.** An earlier draft of this task called it a
  pre-A6 leftover; that was wrong. The root `Cargo.toml` *is* the `solveig`
  package — it declares `name = "solveig"`, depends on `solveig-driver` and
  `solveig-report`, and its binary is `src/main.rs` (48 lines of clap parsing
  plus a call into `Compilation`). It is also the workspace root. Deleting it
  breaks `cargo run` and removes the CLI.
- Accepted deviation from PLAN_OVERVIEW's layout diagram: the CLI lives at the
  repository root rather than in `crates/solveig`. The responsibility split the
  plan actually cares about — a thin CLI over the driver, and the CLI as the
  only diagnostic renderer — is satisfied. **Do not "fix" this by moving the
  crate**; moving the workspace root is churn with no benefit and real risk.
- Remove only genuinely stray empty directories (`compile/`, `resolve/`) if
  they exist and are untracked.
- Acceptance: no non-test file over ~700 lines in those crates; zero
  `Result<_, String>` in `crates/`; `cargo run -- --project-root examples/...`
  still works; goldens unchanged.

## M2 GC root audit and stress mode

**Do this before M3**, so the trampoline has a test that proves it fixed
something.

**Context**: `crates/solveig-vm/src/vm/gc.rs` — roots are the value stack,
`binding_buffer`, globals, the nullary-constructor cache and the bool cache.
`perform_io` holds `continuation` and `next` in Rust locals across calls that
can allocate.

- Add `SOLVEIG_GC_STRESS=1` (collect at a low fixed allocation threshold) and
  `SOLVEIG_GC_THRESHOLD=<n>` for explicit threshold overrides, including
  `SOLVEIG_GC_THRESHOLD=1` when collect-at-every-allocation debugging is needed.
- Introduce a `Roots` abstraction: one place enumerating every root, used by
  the collector and by a debug-mode assertion that walks the heap after
  collection and verifies nothing reachable was freed.
- **Write the reproducing test first**: an IO program performing ~200k binds
  where each step allocates (read a line from supplied stdin, append, print),
  run under stress mode. Expect a failure today — an ICE, a wrong result, or a
  crash.
- **Record the observed behavior in DECISIONS.md before changing anything.**
  If it does *not* fail, say so explicitly: the analysis in
  SOLVEIG_REVIEW_2.md §4.1(b) would then be wrong and the owner needs to know.
  The trampoline is still required regardless, for the stack ceiling.
- Document the root set in a `//!` header on the GC module, with an explicit
  instruction that any future VM state holding `Value`s must update it.

## M3 Trampolined IO machine

**Context**: `Vm::perform_io` handles `Bind` by recursing into Rust, so native
stack grows per IO step. Any `repl`-style loop or `mapIO_` over a large list
hits a ceiling in the tens of thousands of steps. `examples/scry` already has
this shape.

- Replace the recursion with an explicit machine held **inside VM state**, so
  it is a GC root:
  ```
  current: Value                 // action being performed
  io_stack: Vec<IoFrame>         // continuations awaiting a result
  enum IoFrame { Bind(Value) }   // grows in P (Catch) and J (interruption)
  ```
- Loop: for `Pure(v)`, pop a frame and apply its continuation to `v`, yielding
  a new action; for `Bind(a, k)`, push `IoFrame::Bind(k)` and set
  `current = a`; for a primitive action, perform the effect and treat the
  result as `Pure`. Terminate when `current` is `Pure` and `io_stack` is empty.
- Applying a continuation re-enters the bytecode interpreter. Keep that
  bounded — it runs until it returns a value — and root that value before the
  next allocation. **Phase I removes this re-entry entirely**; M3 only needs to
  remove the *unbounded* recursion.
- Add `io_stack` and `current` to `Roots`.
- Acceptance: the M2 stress test passes; a new golden case runs an IO loop of
  1,000,000 steps in constant native stack (make the regression sharp by
  running the test on a thread created with a small `stack_size`); all IO
  goldens byte-identical.

## Exit criteria

- M2's stress test passes and its pre-fix behavior is recorded.
- IO loops run in constant native stack, proven by a small-stack test.
- `Roots` exists and is documented; `SOLVEIG_GC_STRESS=1` works.
- G leftovers cleared.
- Golden run output byte-identical to the start of the phase.
