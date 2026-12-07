# Solveig — Second Review (post Phases 0–D)

Scope: the state of the repository after the LLM executed Phases 0 through D of
the rebuild plan, checked against (a) the plan documents, (b) the architecture
review that motivated them, and (c) the new direction — VM-first with
concurrency, strong IO, strong LSP, no machine-code backend for now.

Note up front: **`CODE_GUIDE.md` was never in the `plan/` folder.** The executor
worked from the first package only, so none of the Rust-style rules, the
LLM-smell blacklist, the smart-pointer/lifetime policy, or the duplicate-type
registry were ever in force. A meaningful share of the findings in §3 are
things that guide would have prevented; they are not the executor ignoring
instructions.

---

## 1. Verdict

The work is substantial and mostly good. 128 commits, ~27k lines of Rust across
9 crates, 35 golden run cases, 27 golden diagnostic cases, 4 type/warning
golden cases, 76 unit tests, three docs files, and three example projects
including a genuinely non-trivial one (Scry, a mini rule engine in ~700 lines of
Solveig across 6 modules). The DECISIONS.md log is excellent — 33 entries, each
with context/decision/consequences, and the owner's out-of-band approvals are
recorded rather than silently absorbed. Phase gates were respected; the executor
stopped and asked when blocked (the 0.1 clippy blocker is logged as BLOCKED with
an owner decision, exactly as designed).

What genuinely landed as specified:

- **Crate layout** matches the plan almost exactly, including `solveig-report`
  separated from `solveig-base` so passes don't call ariadne.
- **Evidence-producing solver** (C1–C3). `entail`/`entail_inner` is
  THIH-shaped, with given-match → superclass closure → instance match with
  recursive context solving, cycle guard via a `seen` set, and it returns real
  `Ev` terms (`Var`/`Inst`/`Super`). Dictionary desugaring moved to
  `solveig-lower/src/dicts.rs`; the old whole-program `class_elab` rewrite is
  gone (only an empty directory remains).
- **Core linter** (`core_lint.rs`, 1028 lines) with `--verify-core`, plus
  `--dump-evidence`.
- **Exhaustiveness on real tables** with redundancy warnings and golden
  coverage; the Maranget structure survived intact.
- **Language surface**: Float/Char/String, user-defined operators with
  Haskell-2010 fixity resolution, Eq/Ord/Num/Fractional/Show as ordinary prelude
  classes, monadic IO with files and argv, and generic `do` notation with layout
  — the last two both beyond the original plan and owner-approved.
- **Parser recovery** exists (`recover_top_level` with sync keywords) and
  diagnostics accumulate in a sink with severities.

So the skeleton is right. The problems are concentrated in three places: an
identity system that quietly grew a second, global implementation; a driver that
prints diagnostics instead of returning them; and a VM/IO core that has a
correctness bug and a hard scaling ceiling. All three matter *more* under the
new direction than they did under the old one.

---

## 2. The three architectural regressions

### 2.1 A global shadow interner (`legacy_*` registries) — highest priority

`solveig-ast/src/ast.rs` contains five process-global registries behind
`OnceLock<Mutex<…>>`: type constructors, constructors, classes, term names, and
string literals. IDs minted there are tagged with the high bit (`0x8000_0000`)
to distinguish them from "real" ones, and display names are registered into the
global map by production code in `resolver/terms.rs` and `driver/compile.rs`.

This is the exact thing `Session` was introduced to eliminate, and the cause is
visible: **`Session` is never threaded into `solveig-check`, `solveig-lower`, or
`solveig-vm`.** Those crates have no `&Session`, but they need to print names in
diagnostics and pretty types — so a global side-channel was invented to give
them name lookup. It works, but:

- It is process-global mutable state shared across threads, so parallel test
  execution (cargo's default) shares one registry, and ID assignment order
  becomes interleaving-dependent.
- It grows without bound and is never cleared — fatal for a long-running LSP
  where every edit interns new names.
- It splits identity into two systems whose invariants must agree, forever.

**Worse: `TyVarId` is not an identity at all — it's a packed name.**
`legacy_tyvar_id` encodes up to 4 characters of the variable's name in base 40
into the integer, and for names of 5+ characters it **FNV-hashes the name into
24 bits**. Consequences, in descending severity:

1. Two distinct type variables with the same source name get the same
   `TyVarId`. Nested/shadowed binders (`f : forall a. (forall a. a -> a) -> a`)
   and a class parameter colliding with a method's own quantifier alias to one
   identity. There is already a symptom in `env.rs`
   (`class_method_scheme_for_term_lookup` explicitly de-duplicates quantifiers
   by id) — that dedup is papering over the aliasing.
2. Distinct long names can collide via the hash (24 bits, ~16M space).
3. Type variables with names longer than 4 characters **cannot be displayed** —
   `tyvar_display_name` rejects `len > 4` and falls back to `t2952790016`. A
   user writing `forall element. …` sees that in error messages and hover.

Point 3 is user-visible today and trivially demonstrable; points 1–2 are latent
soundness hazards. I could not run the compiler (no cargo in this environment),
so I'd treat these as "verify with a test first, then fix" rather than
"certainly broken" — but the encoding is unambiguous in the source.

### 2.2 The driver prints diagnostics instead of returning them

`check_project_modules` creates a **fresh `Session` internally**, runs the
pipeline, calls `emit_session_diagnostics` (→ ariadne → stderr), returns
`Err(String)`, and drops the Session. `Compilation` retains
`CompilationArtifacts` (good — hover works), but not the Session that gives the
artifacts' `Symbol`s and `FileId`s meaning. That is precisely why §2.1's global
registry had to exist.

For the LSP this is the blocking issue: there is no API returning
`Vec<Diagnostic>`, no way to feed in-memory buffers instead of files, no way to
retain interner/source map across requests. The *diagnostic data model* is
right (code, severity, primary/secondary labels, notes) and maps cleanly to LSP;
only the driver's shape is wrong. This is a contained refactor, not a rewrite.

Related: `run_project_capture` and friends are `Result<_, String>` throughout the
driver (32 sites), and `Compilation` mixes checking, Show-wrapper synthesis,
builtin registration (300+ lines of `primitive_builtin_specs`), evidence
dumping, and hover in one 1835-line file.

### 2.3 Panics and stringly errors remain in the back half

Invariant I2 held well in the front half (69 `ICE:`-prefixed expects), but:

- `solveig-lower/src/lowering.rs` panics on unbound variables, holes
  (`"Program is incomplete and contains holes. Aborting compilation."` — a
  *user* condition), missing evidence, and bad dictionary shapes.
- `vm.rs`: `GlobalSlot::Evaluating => panic!("cyclic global {}", index)` — a
  user-writable cyclic top-level definition kills the process instead of
  producing a `RuntimeError`, even though B4 introduced `RuntimeError` for
  exactly this.
- 93 panic/unreachable sites total; 24 non-ICE.

Under the new direction (long-running VM, LSP), any panic reachable from user
input is a crash of a server, not a CLI exit.

---

## 3. Code-quality findings (what CODE_GUIDE would have caught)

- **Duplicate types.** `IRPattern`, `CCPattern`, and `BytePattern` are three
  structurally identical enums (`Var | Wild | Con | Lit`), two of them with an
  identical `binder_count` implementation. `IRCaseArm`/`CCCaseArm` likewise.
  This is the failure mode you predicted. (Note: `IRExpr` vs `CCExpr` being
  distinct *is* legitimate — different invariants — the patterns are not.)
- **Giant files** persist: `ast.rs` 2448, `vm.rs` 2066, `compile.rs` 1835,
  `parser.rs` 1687, `resolve/project.rs` 1277, `exhaustiveness.rs` 1264. A7 split
  the checker but nothing else.
- **`base/src/utils/`** survived as a junk-drawer module; `utils/span.rs` is now
  a single re-export line.
- **Strings still carry semantics in the AST**: `TermExpr::Abs(String, …)`,
  `Let(String, …)`, `Pattern::Var(String)`, and `name`/`short_name: String` on
  most definition structs — alongside the `Symbol`/`DefId` that were supposed to
  replace them. `TypeExpr` is a type alias for `Ty`, so both spellings exist.
- **No `FxHashMap` anywhere** (299 `HashMap` uses); no workspace clippy lint
  config; ~650 `.clone()` sites.
- **Docs**: 14 doc comments and zero `//!` module headers in 27k lines. Only 6
  theory citations, though the ones present are exactly right (Maranget in
  exhaustiveness, THIH §7.3 at `entail`, Haskell 2010 §10.6 at fixity).
- Cosmetic: `SufraceConstructor` typo (4 uses); empty `class_elab/` directory;
  `slab`/`petgraph` still in workspace deps.

None of this is alarming individually. Collectively it's the drift a style
guide exists to prevent, and it's cheap to fix now versus after another 20k
lines.

---

## 4. The VM, IO, and concurrency — the new direction

Your instinct to drop Cranelift and invest in the VM is, I think, right for this
project: a concurrent, well-scheduled VM with excellent IO is a much better fit
for "practical language" than an AOT backend you'd have to re-teach about
threads, GC, and effects. But the current VM needs one structural change before
any of it works, and that change happens to fix an existing bug.

### 4.1 The IO interpreter is natively recursive — hard ceiling + latent GC bug

`Vm::perform_io` handles `Bind` by recursing into Rust:

```rust
IoAction::Bind { action, continuation } => {
    let value = self.perform_io(program, action, io)?;
    let next  = self.call_value_for_result(program, continuation, &[value])?;
    self.perform_io(program, next, io)          // not a tail call in Rust
}
```

Two consequences.

**(a) Native stack growth per IO step.** Every performed bind adds Rust frames
that don't unwind until the whole program finishes. `examples/scry`'s `repl`
loop recurses as an IO action; so does any `mapIO_` over a large list or any
server-style loop. This caps IO-driven programs at roughly tens of thousands of
steps before a native stack overflow — the opposite of "IO is really good".

**(b) Unrooted values across allocation — likely GC bug.** The GC's root set is
the VM stack, `binding_buffer`, globals, the nullary-ctor cache, and the bool
cache. Values living only in Rust locals are **not** roots. In the `Bind` arm,
`continuation` is copied out of the heap object and then held across
`self.perform_io(program, action, io)?`, which can allocate (`alloc_str` on
`readLine`/`readFile`, list building on `getArgs`) and therefore collect. Same
for `next` across the final recursive call. If a GC cycle fires there and the
closure isn't reachable from a real root, it is swept and the `ObjId` dangles —
producing either an ICE or, if the slot is reused, silent corruption.

The GC threshold is 32,768 allocations, which is why no golden case has hit it:
they're all small. The test that would prove it: an IO loop of ~200k steps where
each step allocates strings (e.g. read a line, append, print), run with a
temporarily lowered GC threshold (or a `SOLVEIG_GC_STRESS=1` mode collecting on
every allocation). I'd write that test *before* believing the current
implementation is sound.

**Both problems have the same fix**, and it's the fix concurrency needs anyway:
turn `perform_io` into an explicit state machine — an IO continuation stack held
*inside the VM struct* (so it's a GC root), with a loop that pops one action at
a time. No Rust recursion, constant native stack, all live values rooted.

### 4.2 What the current design gets right for concurrency

The D6 decision to make IO actions **inert heap values** (`IoAction::Pure/Bind/
Print/ReadLine/...`) rather than side-effecting closures is, in hindsight,
excellent groundwork. An inert action tree plus an explicit continuation stack
*is* a suspendable process. Once §4.1's trampoline exists, "green threads" is
mostly bookkeeping: a process = {pc, chunk, frame base, value stack,
continuation stack, IO continuation stack, heap}, and a scheduler round-robins
them with a reduction budget.

Also already in place: tail calls (constant stack for pure loops), a mark-sweep
GC whose logic ports to per-process heaps, an `IoRuntime` already abstracted over
`dyn BufRead`/`dyn Write`, and `Value: Copy` with `ObjId(u32)` indices.

### 4.3 What must change for concurrency

1. **Separate `Process` from `Runtime`.** Today `Vm` owns stack + heap + globals
   + caches as one struct, and `exec*` is a free function over it. Split into:
   `Runtime` (bytecode program, globals, constructor tables, scheduler,
   IO/port threads) and `Process` (registers, stacks, its own heap, mailbox,
   reduction counter). This is a mechanical but wide refactor — do it before
   adding features, not after.
2. **Preemption.** Add a reduction counter decremented in the `dispatch` loop
   (per call/backward-jump, BEAM-style); on exhaustion, yield to the scheduler.
   Without this, one tight pure loop starves everything.
3. **Memory model.** Two viable choices, and they are quite different:
   - *BEAM style*: per-process heap, messages **copied** on send, per-process GC
     (no global pauses, trivially thread-safe, process death frees its heap
     instantly). Costs: copying large messages; no sharing of big immutable
     structures.
   - *GHC style*: one shared heap, green threads on N capabilities, parallel or
     stop-the-world GC, messages passed by pointer. Costs: the GC and allocator
     become concurrent code — substantially harder in Rust, and your heap is
     currently a `Vec<Option<HeapObject>>` with a free list, which is not
     thread-safe.
   For a language of this maturity and a single maintainer, BEAM-style isolation
   is dramatically easier to get *correct*, and it composes with the existing
   mark-sweep GC almost unchanged. Shared-heap parallelism can come later as a
   "shared immutable region" optimization if profiling demands it.
4. **Blocking IO must not block a scheduler thread.** Either a dedicated IO
   thread pool with the process parked while a request is outstanding (BEAM's
   dirty schedulers / async threads), or non-blocking IO with a poller. The
   inert-action design makes this natural: a `ReadLine` action parks the
   process, the IO thread fulfils it, the scheduler resumes it.
5. **Language surface for concurrency.** Needs a decision (see questions):
   `spawn : IO () -> IO Pid`, `send : Pid -> a -> IO ()`, `receive` with pattern
   matching, links/monitors? Or channels (`Chan a`, `newChan/readChan/writeChan`)
   without process identity? Or `async`/`await` futures? Typing matters: BEAM
   mailboxes are untyped; in a typed language you'll want either typed channels
   (easy, principled) or a per-process message type parameter (`Pid msg`).

### 4.4 What "really good IO" needs beyond this

Current IO is: print, readLine, getArgs, whole-file read/write/append. Gaps that
matter for practical programs, roughly in priority order:

- **Error handling.** Every IO failure is a fatal `RuntimeError` that kills the
  program. There is no way to catch a missing file. You need either
  `IO (Result e a)`-returning primitives, or exceptions with
  `catch : IO a -> (IOError -> IO a) -> IO a`. This is a language-design
  decision and it should be made *before* the API grows.
- **Handles and streaming**: `openFile`/`hGetLine`/`hPutStr`/`hClose`, stdin as
  a handle, line/chunk streaming for files that don't fit in memory.
- **Bytes vs text**: a `Bytes` type distinct from `String`, with encode/decode.
  Currently everything is UTF-8 text and binary files are unrepresentable.
- **Environment and process**: env vars, exit codes, spawning subprocesses,
  working directory.
- **Time and randomness**: monotonic clock, wall clock, sleep, RNG seeding.
  (`sleep` also interacts with the scheduler.)
- **Network** (if you want servers): TCP listen/accept/read/write, which is
  really only sane after §4.3's parked-process model exists.
- **Buffering**: `printStr` currently flushes after every write. Fine for
  prompts, bad for throughput; needs explicit buffering modes.

### 4.5 Where this leaves Phase E

The existing `PHASE_E_BACKENDS.md` (ANF → Cranelift → shadow-stack GC → Perceus
notes) should be retired and replaced. But **E1 (ANF) is still worth keeping**,
for different reasons than originally stated: ANF makes the bytecode compiler
simpler, makes reduction-point placement obvious for preemption, and makes any
future JIT possible without redoing the frontend. It's no longer a prerequisite,
though — it can follow the process/scheduler work rather than precede it.

---

## 5. LSP readiness — the honest gap

Present: structured `Diagnostic` with severity and multi-label support; a
recovering parser; per-module checking with retained artifacts; a `hover(file,
offset)` API; resolution side tables were specified in A4 (worth verifying they
were actually populated); `HoleInfo` preserved.

Missing, and each is a real work item:

1. A driver API that **returns** diagnostics rather than printing them, and
   accepts in-memory document contents (`didChange` has no file on disk).
2. A `Session` (or equivalent) that **outlives** a compilation, so symbols and
   spans stay meaningful — this is the same fix as §2.1/§2.2.
3. Byte-offset → UTF-16 position conversion (LSP's coordinate system), with
   tests on multibyte lines. `SourceMap::line_col` exists but is byte/char based.
4. Goto-definition wiring from the resolution side tables.
5. Cancellation/debounce, or at minimum a re-check that's fast enough to run per
   keystroke. Right now every check re-parses and re-checks the whole prelude
   (562 lines) plus every module from scratch. That's probably still fast enough
   at this project size, but it should be measured before designing around it.
6. Semantic tokens / incremental sync are optional for v1; document sync as
   full-text is fine.

---

## 6. Recommended re-plan (shape only — details after your answers)

I'd restructure the remaining work as five phases, in this order:

- **Phase G — Foundation repair** (before any new feature). Retire the
  `legacy_*` registries: thread `Session` into check/lower/vm or give the
  compiler an explicit `Names` table passed through the pipeline; make
  `TyVarId` a real identity (fresh counter + a side table of user-facing
  names, so shadowing and long names both work); delete duplicated pattern
  types; convert lowering/VM panics to diagnostics/RuntimeError; split the
  three giant files; adopt CODE_GUIDE + type registry. Tests: the shadowed
  higher-rank case, a `forall element.` display case, and the golden suites
  unchanged.
- **Phase H — Driver/LSP API.** Retained session; diagnostics returned; virtual
  file contents; UTF-16 positions; then the tower-lsp server with diagnostics,
  hover, goto-def, holes.
- **Phase I — VM restructure.** Trampolined IO machine (fixes §4.1a and §4.1b);
  GC stress mode + the IO-allocation stress test; `Runtime`/`Process` split;
  reduction counting and a scheduler with a single process. No user-visible
  change; goldens must stay byte-identical.
- **Phase J — Concurrency surface.** spawn/send/receive or channels per your
  decision; parked processes for blocking IO; IO thread pool; deterministic
  tests for concurrent programs (this needs its own testing strategy —
  scheduler seeding, deterministic round-robin mode).
- **Phase K — IO depth.** Error model first, then handles/streaming, bytes,
  env/process, time/random, optionally network.

ANF, a REPL, and any JIT sit after these as optional work.

---

## 7. Smaller findings worth logging

- `Interner::intern` does `Box::leak` per unique string. Acceptable in a batch
  compiler; in an LSP it's an unbounded (if slow-growing) leak. Switching to an
  arena owned by the Session, or `lasso`, removes it — and is required anyway
  once the Session is long-lived.
- `Session::str` returns `&'static str`, which only type-checks *because* of the
  leak. If interning changes, this signature must change to a lifetime tied to
  `&self`; that ripple is worth doing deliberately in Phase G.
- `check_project_modules` re-parses and re-checks the prelude on every
  invocation, including every test. A cached, pre-checked prelude artifact is
  low-hanging fruit for both LSP latency and test suite speed.
- `PRELUDE_PRIM_SRC` is `""` — the prim module is virtual, which is fine, but it
  reads as a bug at first glance and deserves a comment.
- The empty `crates/solveig-check/src/inference/class_elab/` directory should be
  deleted.
- `docs/tutorial.md`, `docs/prelude.md`, `docs/diagnostics.md` are good and
  worth keeping current — add them to each phase's exit criteria so they don't
  rot.
