# LIBRARIES.md — approved dependencies, and what they replace

Policy: **prefer a well-maintained library over hand-rolled code for anything
that is not Solveig-specific domain logic.** Type checking, evidence solving,
exhaustiveness, bytecode and GC are domain logic — write those. Offset
arithmetic, snapshot testing, bitflags and pretty-printing are not — take those.

A crate listed as **approved** may be added by the executor without asking,
*in the crate/phase named*, with a one-line DECISIONS entry recording the
addition. Anything not listed requires owner approval. Crates listed as
**rejected** must not be added; the reasoning is recorded so it is not
re-litigated.

Add `lints.workspace = true` to every new crate's `Cargo.toml` (see
CODE_GUIDE §14 — workspace lints are not inherited automatically).

Owner-approved during V3 raw TLS work on 2026-09-02: `solveig-vm` may depend
directly on `rustls` 0.23.46 and `rustls-platform-verifier` 0.7.0, and the root
test target may use `rustls` 0.23.46 as a development dependency. The narrow
`Arc<ClientConfig>`/`Arc<ServerConfig>` ownership required at Rustls library
boundaries is also approved; it does not permit Arc-backed VM state or a new
shared-state abstraction.

---

## Approved: core compiler

| Crate | Where | Replaces / why |
|---|---|---|
| `logos` | solveig-syntax | Lexer DFA generation. Already in use. |
| `text-size` | solveig-base | `TextSize`/`TextRange` newtypes with correct arithmetic, replacing hand-rolled `Span { start: u32, end: u32 }`. From the rust-analyzer ecosystem, semver-stable. |
| `line-index` | solveig-base | Offset ↔ (line, column) with **UTF-8, UTF-16 and UTF-32** support. Replaces the hand-rolled H10 conversions. Keep the existing test battery as verification of the swap. |
| `la-arena` | solveig-syntax, solveig-ast | `Arena<T>` + typed `Idx<T>`, replacing repeated `XxxId(u32)` + `Vec` + `index()` boilerplate. The VM removed its append-only process arena in HARDEN-004 because process storage must be reclaimed and reused independently of stable thread identity. |
| `rustc-hash` | everywhere | `FxHashMap`/`FxHashSet`. Already in use. |
| `indexmap` | where ordering must be stable | Deterministic iteration at hash speed. Use **only** where `BTreeMap` was chosen for stability rather than sortedness. `BTreeMap` stays where sorted order is the requirement. |
| `petgraph` | solveig-check, solveig-resolve | SCC and topological sort. Already in use. |
| `ena` | solveig-check | Union-find inside the **single shared kind unifier** (task R7). **Not** for the type checker — see rejected list. |
| `bitflags` | solveig-ide | Replaces the hand-rolled `SourceSemanticTokenModifiers(u8)` with its manual `empty`/`one`/`with`/`contains`. |
| `thiserror` | all error-owning crates | Removes `Display`/`source` boilerplate on `ResolveError`, `KindError`, `TypeError`, `DriverError`, `RuntimeError`, `LexError`. Errors still convert to `Diagnostic`; `thiserror` only handles the plumbing. |
| `camino` | solveig-driver, solveig-package | `Utf8Path`/`Utf8PathBuf`, removing the `to_str().expect(...)` dance and making paths directly displayable. |
| `walkdir` | solveig-driver | Recursive module discovery, replacing hand-rolled traversal. Handles symlink loops and permission errors. |
| `pretty` | formatter (Phase T) | Wadler/Lindig layout combinators. The `group`/`flatten` fitting logic is subtle, pure algorithm, and not worth owning. |
| `toml` + `serde` | solveig-package (Phase S) | Manifest parsing. |
| `clap` | solveig | CLI. Already in use. |
| `ariadne` | solveig-report **only** | Terminal diagnostic rendering. Already in use. |

## Approved: language server

| Crate | Where | Notes |
|---|---|---|
| `async-lsp` | solveig-lsp | **Replaces `tower-lsp`**, which is unmaintained (last release 0.20, 2023). `async-lsp` takes `&mut self` for notifications and returns futures for requests, which is exactly the snapshot architecture task R9 needs — tower-lsp's `&self` model is *why* the current server wraps everything in `Arc<Mutex<ServerState>>` and blocks hover during a check. |
| `lsp-types` | solveig-lsp | Use the version `async-lsp` re-exports rather than declaring it separately, to avoid version skew. |
| `tracing` + `tracing-subscriber` | solveig-lsp, solveig | Structured logging. The server currently has **none**, which is why editor misbehaviour has been hard to diagnose. Route to a file and to the LSP output channel; `async-lsp` has a tracing layer. |

## Approved: tests and tooling

| Crate | Where | Notes |
|---|---|---|
| `insta` | tests | Snapshot testing with `cargo insta review`. Replaces the hand-written golden runners and `UPDATE_GOLDEN=1`. Migrate the run/diag/CST/hover suites; keep the fixtures. |
| `tempfile` | tests | RAII temp directories. The current `temp_root` uses clock-based names and manual cleanup, leaking directories when a test panics. |
| `pretty_assertions` | tests | Structural coloured diffs on `assert_eq!` failure. |
| `proptest` | tests | Properties, specifically the formatter's round-trip and idempotence gates (Phase T). |
| `arbitrary` + `cargo-fuzz` | fuzz targets | Four bounded targets: arbitrary-byte and structured-depth parser input; freely malformed bytecode at the verifier boundary; structure-aware verifier corruptions covering every `BytecodeErrorKind`; and checked source through verification and VM execution. Malformed bytecode is never executed. Fuzz-only dependencies stay outside the production workspace graph. |
| `divan` **or** `criterion` | benches (Phase O) | Pick one at task O1 and record which. `divan` is simpler; `criterion` is the standard. |

## Approved at point of need (raise a DECISIONS entry first)

| Crate | Where | Notes |
|---|---|---|
| `crossbeam-channel` | solveig-vm (Phase I task I7) | The scheduler must wait on *either* an IO completion *or* a timer deadline; `std::sync::mpsc` cannot select. |
| `getrandom` | solveig-vm (Phase V task V3) | Portable access to the operating system's cryptographically secure random source for `secureRandomBytes`; replaces platform-specific syscalls and device paths. Seeded `StdGen` remains Solveig-owned SplitMix64 state. |
| `mio` | solveig-vm (Phase J task J5) | Owner-approved in decision #95 after the four-worker pool failed the many-socket capacity measurement; replaces per-socket blocking workers with one readiness loop. |
| `url` | solveig-vm (Phase V HTTP) | Owner-approved in decision #162 for RFC URL parsing, relative redirect resolution, and UTF-8 query/form percent encoding; replaces hand-written URI and form logic. |
| `num-bigint` | solveig-vm (numeric foundation) | Owner-approved in decision #171; provides the canonical arbitrary-precision signed integer implementation behind language `BigInt`. |
| `num-integer` | solveig-vm (numeric foundation) | Owner-approved in decision #171; supplies defined floor-division operations for `BigInt` rather than duplicating signed quotient/remainder logic. |
| `num-traits` | solveig-vm (numeric foundation) | Owner-approved in decision #171; supplies checked primitive conversions and numeric classification shared by the `BigInt` boundary. |
| `libm` | solveig-vm (numeric foundation) | Owner-approved in decision #171; supplies a small elementary-function implementation for `std.math` without a second math abstraction. |
| `smallvec` | solveig-lower (Phase O) | Profile-selected two-slot capture-source and application-spine work vectors. AST vectors and persistent closure nodes stay unchanged because their measured owner-size growth outweighs broader inline coverage. |
| `strum` | anywhere with large enum→string matches | Only if the hand-written `Display`/name matches for `SyntaxKind`/`Token` prove large enough to matter. |
| `anstream` / `anstyle` | solveig | Only if ariadne's colour handling proves awkward for the no-colour test path. |

## Rejected, with reasons

| Crate | Why not |
|---|---|
| `rowan` | Green/red trees exist to make incremental reparsing cheap on million-line codebases. Solveig's CST is hand-rolled by locked decision 21; a plain arena is readable and sufficient. |
| `salsa` | Would require every pass to be a pure query. The blocker is concrete: `Names` is mutated incrementally through checking, so a module's artifacts are not currently a pure function of its inputs. Revisit **only** if, after Phase R, full re-check exceeds ~200 ms on a real project *and* profiling shows recomputation of unchanged work. |
| `gc-arena` | Safe GC via branded `'gc` lifetimes and a `Collect` trait. Collides with CODE_GUIDE §4 (no lifetimes on stored types) and with the index-based `ObjId` heap that makes precise rooting and forwarding pointers tractable. It is also incremental mark-sweep, not generational copying. Adopting it means abandoning the Phase I design. |
| `ena` for the **type** checker | The checker is Dunfield–Krishnaswami with an *ordered* context; ordering is load-bearing for higher-rank soundness (an existential may only be solved to a type whose variables appear earlier). Union-find has no notion of scope; using it would permit exactly the unsoundness DK prevents, invisibly. |
| `chumsky`, `nom`, `pest`, `lalrpop` | Hand-written recursive descent is *better* for IDE use: error recovery and lossless trees are what generated parsers are worst at. chumsky was already removed in task 0.1. |
| `anyhow`, `eyre` | Typed error enums converting to `Diagnostic` are strictly better for a compiler. |
| `itertools` | std iterators suffice and it encourages unreadable chains (CODE_GUIDE §9 caps chain length). |
| `derive_more` | Macro-heavy convenience with poor error messages; the derives it replaces are cheap to write. |
| `once_cell`, `lazy_static` | Global mutable state is banned (CODE_GUIDE §6, invariant I3). Phase G deleted the previous global registries; do not reintroduce a mechanism for them. |
| `dashmap`, `parking_lot`, `rayon` | The compiler is single-threaded by design; the VM is single-OS-thread by locked decision 25. |
| `unicode-ident` | Deferred, not rejected. Non-ASCII identifiers need NFC normalization and bidi-control guarding to be responsible, and your case-based constructor/variable distinction cannot express constructors in caseless scripts at all. Widening an identifier class is backward compatible, so deferring costs nothing. Recorded in Backlog with the analysis. |
| `rstest`, `expect-test`, `similar-asserts` | Overlap `insta` and `pretty_assertions`; pick one of each kind. |
| Serialization (`bincode`, `postcard`) | Only needed for on-disk bytecode caching, which G9 explicitly deferred. |

## Adoption order

Highest value per unit of effort, and each is independently landable:

1. `tracing` — you cannot debug the server without it.
2. `insta` + `pretty_assertions` + `tempfile` — shrinks the test harnesses and makes golden failures readable.
3. `async-lsp` — do it as part of task R9 (snapshot architecture), not separately; retrofitting snapshots onto tower-lsp is more work than switching.
4. `line-index` + `text-size` — during the CST repair, since those types are being touched anyway.
5. `bitflags`, `thiserror`, `camino`, `walkdir` — mechanical cleanups, one commit each.
6. `la-arena` — during the CST repair.
7. `ena` — inside task R7's shared kind unifier.
8. `pretty` — when Phase T starts.
9. `proptest`, `cargo-fuzz` — with the tasks that need them.
