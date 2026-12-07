# Phase U — Core libraries and practical standard library

Phase U makes Solveig's library surface coherent before adding more tooling.
It keeps Haskell's useful algebraic vocabulary while preserving Solveig's
strict evaluation, typed errors, package model, and runtime discipline.

Mixfix syntax is not part of this phase. The formatter remains deferred until
Phase U is complete.

## Cross-task rules

- Ordinary source operators are library terms. The syntax layer may reserve
  grammar punctuation and retain prefix negative syntax resolving to `negate`,
  but it must not assign types or implementations to ordinary operator
  spellings.
- Operators and named functions use the same term namespace, import rules,
  fixity metadata, sections, and point-free application path.
- Prelude stays an implicitly imported package. `std` stays an explicitly
  imported package. Compiler primitives remain implementation terms in the
  non-implicit `prelude.prim` module.
- Prelude and std instances use adjacent pattern-matching equation groups where
  they make the definition clearer. Do not force equation groups onto methods
  that are naturally direct primitive forwarders or single equations.
- Public APIs are safe by default. Partial operations return `Maybe` or
  `Result`, and IO resources use explicit bounded/resource-safe operations.
- Benchmarks run only when a representation or performance claim needs them
  and at the phase exit, not after every library edit.
- Every task updates examples, goldens, editor behavior, snapshots, and docs
  affected by its public API changes. Runtime-touching tasks also run the VM GC
  stress suite.

## U1 Core operator and Prelude contract

This task is one deliberate breaking migration. It leaves no transitional
second Prelude API.

- Make ordinary symbolic spellings lex and parse through the generic operator
  path. Keep only genuine grammar punctuation and the documented tight-dot
  qualification rule spelling-specific.
- Preserve Haskell-style fixity resolution, sections, backticked named
  operators, local shadowing, and imported fixities through the existing
  syntax-owned resolution pass.
- Make expression-level `(::)` a first-class term backed by the canonical
  `Cons` constructor identity. List-pattern cons remains constructor-pattern
  syntax; full constructor-operator syntax remains out of scope.
- Retain prefix negative syntax as the single transitional operator-shaped
  syntax rule and resolve it to the Prelude `negate` method.
- Split the current Prelude sources into focused modules for fundamental
  classes, instances, functions/control combinators, display, and lists.
- Establish the hierarchy `Eq -> PartialOrd -> Ord`, `Num -> Fractional`,
  `Semigroup -> Monoid`, and `Functor -> Applicative -> Monad`, with `Show`
  independent.
- `PartialOrd.partialCompare` returns `Maybe Ordering`; relational operators
  derive from it. `Ord.compare` is total. `Float` implements `Eq` and
  `PartialOrd`, not `Ord`: comparisons involving NaN are unordered, signed
  zeroes compare equal. Add an explicit `totalCompareFloat` for callers that
  deliberately need IEEE total ordering.
- Superseded by owner-approved decision #171: whole-number literals are
  context-sensitive with closed Int/BigInt/Float defaulting, and BigInt is now
  implemented. `Num` remains representation-independent.
- Give every capability one canonical method. Named/symbolic alternatives are
  ordinary aliases rather than reciprocal class defaults. Arithmetic and
  equality operators remain canonical; `fmap`/`apply`/`bind`/`combine` are
  canonical named methods with `<$>`/`<*>`/`>>=`/`<>` aliases.
- Do not add strict `&&` or `||` with false short-circuiting semantics.
- Rewrite Prelude instances with equation groups where reasonable, add the
  fundamental `Either`, `Result`, `String`, and structural instances justified
  by the hierarchy, and remove superseded compatibility clutter.
- Keep compiler contracts for do desugaring, `Show`, and `Ordering` centralized
  and migrate them to the final module names.
- Add an end-to-end point-free acceptance fixture covering operator values,
  both section directions, backticks, composition, application, `(::)`, class
  aliases, imported fixities, hover, and runtime behavior.

## U2 Standard-library foundations and collections

- Consolidate the existing `std.bytes`, `std.text`, `std.list`, `std.io`,
  `std.fs`, `std.process`, `std.env`, `std.time`, `std.random`, `std.task`,
  `std.thread`, `std.channel`, and `std.net` APIs around consistent names,
  argument ordering, typed errors, cancellation, and resource cleanup.
- Add bounded/chunk-oriented file, handle, socket, and process operations where
  whole-input APIs are insufficient. Keep whole-input convenience functions
  explicit about allocation and size limits.
- Add a practical immutable `Vector`, ordered `Map` and `Set`, and `Queue`.
  Choose representations only after focused measurement; do not encode these
  as lists while claiming indexed or asymptotic performance they do not have.
- Add only class instances supported by the collection's laws and useful
  operations. Hash collections and a `Hash` class remain deferred until their
  equality/coherence contract is designed.
- Provide deterministic examples and focused performance/correctness coverage
  for indexing, updates, traversal, ordering, queue behavior, chunked IO, and
  cancellation.

## U3 Parsing and JSON

U3 has two independently reviewable pieces. The parser engine and its non-JSON
proof grammar are one piece: the grammar is acceptance evidence for the engine,
not a later integration task.

### U3.1 Generic parser library and proof grammar

- Add a public generic parser-combinator library in `std.parser`, suitable for
  arbitrary user grammars rather than specialized for JSON. The compositional
  type is `Parser input customError value`; an ordinary
  `InputOps input token` value supplies token advancement, positioning,
  checkpoint restoration, and token descriptions without requiring
  multi-parameter typeclasses or type families.
- Keep structured parse errors library-owned while allowing domain-specific
  custom error values. Errors record positions, unexpected input, deterministic
  expected sets, context, custom failures, and an optional structural reason.
- Distinguish empty from consumed/committed results. Choice retries only empty
  failures; `attempt` deliberately restores a checkpoint; `cut` deliberately
  commits. Streaming input distinguishes final end-of-input from needing more
  input, and resumes purely from externally supplied chunks rather than
  performing IO inside a parser.
- Provide documented mapping, application, binding, sequencing, choice,
  repetition/folds, optionality, labels, context, token primitives, explicit
  complete-input parsing, and delayed recursion. Repetition must reject a
  successful parser that made no progress. Prefer static applicative/selective
  structure in examples while retaining monadic bind for genuinely dynamic
  grammars.
- Implement the ordinary `Functor`, `Applicative`, and `Monad` instances and
  prove their Prelude operators, do notation, operator sections, and point-free
  use in the acceptance grammar. Provide `parser <?> expectedName` as the
  std-owned infix label. Keep input-dependent choice explicit as
  `choice ops left right`; do not claim an `Alternative` instance while
  checkpoint restoration still requires the external `InputOps` value.
- Provide complete list, text, and byte adapters plus a persistent feedable
  token-stream adapter. Specialized text/byte scanners may use faster
  primitives without changing the shared combinator semantics.
- Treat public doc comments as the primary learning path: every public type,
  constructor intended for use, runner, adapter, primitive, and combinator
  documents its success, failure, consumption/backtracking, and streaming
  behavior. Add examples where the signature alone is insufficient.
- Prove the library with one non-JSON configuration grammar covering nesting,
  labels, recursion, custom errors, complete parsing, deliberate backtracking,
  and input split across inconvenient stream boundaries. Do not depend on or
  duplicate `solveig-syntax`'s compiler parser.

### U3.2 Efficient JSON

- Implement JSON values, parsing, rendering, and typed decoding on the same
  parser semantics. Parsing operates on bytes, validates UTF-8 and escapes,
  applies explicit resource limits, and uses bulk scanning rather than a
  `Maybe`-allocating byte lookup for every byte.
- Rendering/parsing must round-trip supported values. Arrays use `Vector` and
  objects use ordered `Map`; rendering order is deterministic and duplicate
  object names are rejected by default.
- Keep JSON numbers behind an exact public abstraction so out-of-range decimal
  input is not silently rounded and a future `BigInt` does not require changing
  the `Json` constructors. Reject non-finite floats when constructing or
  rendering JSON.
- Prefer explicit decoder values/functions to a speculative decoding
  typeclass. The direct decoding entry point validates the complete input while
  constructing only the requested result rather than first allocating a full
  JSON tree.
- Run focused measurements only where they choose between byte-scanning or
  representation alternatives; retain the complete benchmark run for U5.

## U4 HTTP and HTTPS

- Add URL, method, header, request, status, and response types plus bounded and
  chunk-oriented body APIs.
- Implement correct HTTP behavior needed by practical clients: content length,
  chunked transfer, connection cleanup, typed failures, cancellation, timeouts,
  redirect policies, and configurable header/body limits.
- Add HTTPS with certificate verification. Any Rust dependency must follow
  LIBRARIES.md approval and receive a DECISIONS entry before adoption.
- Keep deterministic tests on local servers. A live-network example may exist
  as an explicit opt-in demonstration but is not a correctness gate.

## U5 Integrated acceptance, documentation, and phase gate

- Add focused `std.testing` assertions/helpers without inventing a second
  project or test-runner architecture.
- Build and golden-test one real package using files, collections, parsing,
  JSON, HTTP/HTTPS, concurrency, cancellation, and typed errors.
- Deepen the tutorial and module API documentation around strict IO,
  concurrency, resource safety, operators, point-free code, and the new
  standard-library surface.
- Run focused collection/parser/HTTP measurements, then one complete benchmark
  suite at phase exit. Record correctness and performance claims without
  overstating noisy results.
- Run every required workspace gate and VM GC stress. Confirm the shipped and
  embedded Prelude/std snapshots are current and package consumers receive the
  same APIs.

## Exit criteria

- Ordinary operators have one library-owned semantic path and one syntax-owned
  fixity path; point-free and imported uses work in compiler, runtime, and IDE.
- Prelude exposes the final hierarchy and lawful Float ordering policy without
  a compatibility hierarchy beside it.
- Existing std modules and new collections have documented safe/resource-bound
  APIs with representative programs.
- Parser/JSON and HTTP/HTTPS are useful in the integrated acceptance package.
- All workspace gates, runtime GC stress, snapshots, documentation, and the
  phase-exit benchmark record are green.
