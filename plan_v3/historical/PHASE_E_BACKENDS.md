> **CANCELLED 2026-07-28.** Superseded by Phases G–L. See DECISIONS.md #34.
> Kept for history only. Do not execute anything in this file.

# Phase E — Backends: ANF closure IR, Cranelift + GC (VM retained)

Theory: THEORY.md §ANF, §Cranelift, §GC. References: Flanagan et al. "The
Essence of Compiling with Continuations" (ANF); typechecker-zoo
system-f-omega code-generation chapter (type erasure → closure conversion →
Cranelift, the exact shape to follow); Cranelift docs (cranelift-module,
cranelift-jit/object); Appel "Compiling with Continuations" ch. on closure
representation for background.

## Tasks

### E1 ANF-ify closure IR
- Transform `CCExpr` (or introduce `AnfExpr`) so every application argument,
  scrutinee, and constructor field is atomic (var/const), with explicit
  `Let`s introduced for intermediates; `Case`/`If` only in tail or
  let-bound positions per standard ANF. Keep `CallKnown`/tail-call info.
- Bytecode lowering is rewritten against ANF (should SHRINK — the compiler
  stops juggling implicit stack discipline). VM unchanged.
- Property to test: an `anf_wf` linter (atomic-args invariant) run in tests;
  golden suite byte-identical; tail-call depth test still green (ANF must
  preserve tail positions — test is the guard).

### E2 solveig-codegen: Cranelift skeleton, no GC yet
- New crate. Compile ANF → Cranelift IR: uniform 64-bit value repr with
  tagging (recommend: pointer-tagged words — low-bit tag for immediates
  Int(i63? NO — keep Int=i64 boxed-when-needed? DECISION REQUIRED: simplest
  correct v1 is a uniform boxed representation: everything heap-allocated
  except small immediates via 3-bit low tags: int (shifted i61? conflicts
  with i64 semantics)). RESOLUTION, locked: v1 uses a two-word
  `{ tag: u64, payload: u64 }` uniform value OR full boxing with i64 ints
  boxed. Pick full-word i64 ints with boxing (correct, slow, simple);
  pointer tagging is a recorded future optimization. Do not spend time on
  clever layouts in v1.)
- Runtime support lib (`solveig-rt`, Rust, staticlib or linked-in for JIT):
  alloc, closures, PAP handling (follow the "eval/apply" scheme — see
  THEORY.md: Marlow & Peyton Jones "Making a fast curry" — implement
  eval/apply generic-apply entry points, matching the VM's PAP semantics),
  builtins (shared table with the VM where possible — factor builtins into
  a backend-neutral crate section), string ops, IO.
- Milestone: `smoke_arith` and `hello world` golden cases pass under
  `solveig --backend=cranelift` (JIT first; AOT object emission optional
  later). Add a CI-style test matrix: every golden run case runs under BOTH
  backends with identical output (introduce a per-case `skip-cranelift`
  marker for temporarily unsupported cases and burn the list down task by
  task).

### E3 Tracing GC for the Cranelift runtime
- Precise GC via shadow stack (explicit root registration in generated
  code — simplest precise option; follow the well-trodden LLVM/shadow-stack
  pattern) + mark-sweep over the runtime heap (port the VM heap's
  mark-sweep structure). Safepoints at allocation. GC stress mode env var
  (`SOLVEIG_GC_STRESS=1` collects every alloc) used in tests.
- Burn down `skip-cranelift` until the full golden matrix is green,
  including GC stress on the stress-test cases.

### E4 Backend parity + REPL positioning
- `solveig run` defaults to cranelift-JIT; `solveig repl` (minimal:
  read a definition or expression, check, run on the VM, print — line-based,
  no fancy editing) uses the VM. Document that VM = REPL/reference,
  cranelift = deployment.
- DO NOT delete VM paths (locked decision #10).

### E5 [documented non-task] Perceus
- Write `docs/perceus-notes.md`: what would change (ANF ownership pass,
  dup/drop insertion, reuse analysis, RC heap replacing tracing GC, no
  cycles because no mutation), citing Reinking–Xie–de Moura–Leijen PLDI'21.
  No implementation.

## Exit criteria
- Full golden matrix green on both backends (no remaining skips), GC stress
  green, tail calls verified on cranelift (deep recursion case), REPL smoke
  test.

---

# Phase F — LSP server v1

Theory/refs: LSP 3.17 spec; `tower-lsp` crate docs.

### F1 solveig-lsp crate
- tower-lsp server over `solveig_driver::Compilation`: didOpen/didChange
  (full-text sync v1) → re-run parse→resolve→check for the changed module
  and its dependents (module graph already known) → publishDiagnostics
  (convert Diagnostic: byte spans → UTF-16 line/col via SourceMap — write
  the UTF-16 conversion carefully with tests on multibyte lines).
- hover: B6's `hover` API. definition: A4's resolution side tables.
  Typed holes: surface `HoleInfo` as diagnostics with related info +
  suggestions in the message (decision #8).
- Tests: harness-driven (spawn server in-process, feed LSP messages,
  assert diagnostics for the golden diag fixtures; hover on a fixture).

### F2 VS Code wiring
- Update `solveig_vscode` to launch the LSP (extension.js: add client);
  keep the TextMate grammar; update grammar for new tokens (floats,
  strings, chars, operators, fixity keywords).

## Exit criteria
- Editing a broken fixture in tests produces correct diagnostics; hover and
  goto-def work on fixtures; extension runs locally (manual check by owner).
