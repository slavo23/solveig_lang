# Phase V — Module boundaries and practical standard library

Phase V turns the technically capable Phase-U library surface into a cohesive
general-purpose platform. It establishes package boundaries before expanding
the libraries, then uses one strict streaming, error, resource, text, and
collection vocabulary across filesystem, process, parsing, JSON, HTTP, and
networking APIs.

The phase is deliberately four outcome-sized tasks. V1 prevents implementation
details added by later tasks from becoming accidental public contracts. V2
defines the shared pure and resource-safe foundations. V3 builds practical
effects on those foundations. V4 performs the complete migration and proves
the resulting surface as one product.

## Cross-task rules

- Solveig remains strict. Incremental or unbounded data uses `Stream`, never a
  lazy `List` or hidden lazy IO.
- Public convenience is not the enemy of safety. Trusted whole-input operations
  keep concise names such as `readFile` and `fetch`; bounded policy uses explicit
  `*With` or `*Limited` forms, and large or indefinite input uses scoped streams.
- Expected failure is represented by `IO e a` or `Either e a`. Defects and
  interruption remain separate channels. Safe canonical APIs do not throw a
  defect for an empty collection, failed parse, invalid encoding, bad index, or
  host failure.
- Prelude contains only vocabulary nearly every program wants implicitly.
  Domain policy, resource APIs, concrete collection algorithms, codecs, and
  protocol types stay in explicit `std.*` modules.
- Public representations are opaque unless construction and matching are part
  of the type's intended contract. No public API exposes balancing nodes,
  parser continuations, HTTP host handles, stream resource tokens, builders, or
  other implementation machinery.
- High-level semantics are written in Solveig. Rust primitives are limited to
  host access and measured packed-data hot paths that cannot be expressed with
  the required asymptotics. A primitive may replace an implementation behind
  the same public API; it does not create a parallel `fast*` surface.
- Names and argument order are consistent across concrete modules. Transform or
  configuration arguments come first, key/index arguments next, and the value
  being operated on last. Module qualification resolves ordinary vocabulary
  such as `map`, `size`, `empty`, and `fromList`.
- Every public item documents totality, expected errors, evaluation/strictness,
  asymptotic time and meaningful allocation behavior, units, resource
  ownership, cancellation, and determinism where those properties apply.
- Tests are hermetic. HTTP and network correctness uses loopback fixtures;
  concurrency uses deterministic scheduling and virtual time. Live services
  may appear only in explicit opt-in examples and never in a correctness gate.
- Benchmarks choose representations and validate material performance claims.
  They do not run after every library edit, per the owner's standing policy.
- Each task removes superseded APIs in the same migration. No compatibility
  hierarchy, duplicate stream protocol, duplicate error renderer, or old/new
  collection surface remains beside the final one.

## V1 Complete module boundaries and coherent instances

V1 is one deliberate breaking source migration. Syntax belongs to
`solveig-syntax`; visibility, import filtering, re-export closure, ambiguity,
and instance ownership belong to `solveig-resolve`; the driver only orchestrates
the resulting APIs. Formatter and IDE behavior consume the retained CST and
resolved facts rather than rebuilding module semantics.

### Visibility model

- A declaration is **package-internal by default**: every module in the same
  package can import it, while dependency packages cannot.
- One optional top-level `export (...)` directive publishes named declarations
  to dependency packages. An absent or empty export directive publishes no
  declarations. There is no legacy export-all mode.
- One optional top-level `private (...)` directive restricts named declarations
  to their defining module. Private names cannot be imported by sibling modules,
  exported, or re-exported.
- Visibility is centralized. Declarations do not carry scattered `public` or
  `private` modifiers, and module names remain derived from package paths rather
  than repeated in a `module M where` header.
- A module retains a complete local API plus a public external projection.
  Filtering the public projection must never destroy package-internal facts,
  documentation, IDE navigation, or the typed API needed by sibling modules.

The module header contains visibility directives, re-exports, and imports in
any source order before the first declaration. Each visibility directive
appears at most once except `reexport`, which may appear once per source module.
The formatter preserves header-item order and leaves one blank line before
declarations. A header item after the first declaration is an error because
these declarations are module-wide rather than lexical.

```solveig
export (Config, Either(..), run, (<+>))
private (parseHeader, rebalance)
reexport package.protocol(Status(..), renderStatus)

import std.text
import std.map as Map
import std.list(map, fold, length as listLength)
import std.json(*)
```

### Entity syntax

- `name` selects a term, type alias, class, or opaque data type according to
  its namespace. Namespace ambiguity in one list is an error.
- `T` selects a data type without constructors. External code can mention the
  type but cannot construct or pattern-match its representation.
- `T(..)` selects a data type and all of its constructors. Partial constructor
  lists are deliberately absent: a representation is either abstract or open.
- A class is indivisible. Selecting the class selects its methods, defaults,
  superclasses required for checking, and associated fixities. Selecting a
  method without its class is an error.
- Ordinary operator names use their term form in parentheses, such as `(<+>)`.
  Operators and named terms otherwise share import, export, rename, ambiguity,
  fixity, point-free, documentation, and IDE behavior.
- Fixity metadata follows an exported/imported/re-exported operator. It is not
  a separately selectable entity and cannot leak for a hidden operator.
- Type aliases are selected by name and remain transparent according to their
  existing semantics; data-type opacity does not create a second alias rule.
- Duplicate, unknown, private, or contradictory selections are structured
  resolver diagnostics with precise spans.

### Imports and re-exports

- `import M` makes `M.name` available and imports no names unqualified.
- `import M as Alias` makes `Alias.name` available and suppresses the default
  qualifier.
- `import M(a, T, U(..))` retains the qualifier and additionally introduces the
  selected names unqualified.
- `import M(*)` explicitly introduces every visible entity unqualified while
  retaining the qualifier. This is intentionally conspicuous at call sites.
- `import M(length as textLength)` renames only the unqualified binding; the
  module-qualified original remains `M.length`. Renames apply to terms, types,
  aliases, classes, and open data types, but constructor names inside `T(..)`
  are never individually renamed.
- There is no `hiding` and no import-order winner. Two unqualified imports of
  the same namespace/name are an ambiguity diagnostic unless they resolve to
  the same definition identity. Qualification always remains available.
- `reexport M(spec)` creates a qualified dependency on `M` and publishes the
  selected portion of `M`'s external API. It does not introduce unqualified
  local names. A module that also needs unqualified names imports them
  explicitly. Re-export chains are closed transitively and cycle-checked by the
  existing deterministic module graph.
- A module may re-export only declarations already public from `M`; it cannot
  widen package-internal or private visibility across a package boundary.
  Within the same package it may publish a package-internal declaration unless
  that declaration is private.
- Implicit Prelude modules use the same visibility and API machinery. Implicit
  import introduces their published names unqualified, exactly once; no
  compiler-only visibility exception is added.

### Instance coherence

- Instance availability is determined by the complete package dependency graph,
  not by whether a source module happened to import an instance module.
- Instances have no private visibility and are never listed in import/export
  directives. A package either contributes a coherent instance or does not.
- An instance is owned when its package owns the class or the outermost applied
  type constructor. Every other instance is an error, not a warning.
- Duplicate or overlapping instances anywhere in the visible package graph are
  deterministic errors, including instances that no current expression uses.
- Classes remain single-parameter, so ownership and overlap retain one canonical
  head. Type aliases are expanded before ownership and overlap checks.
- Checking order must not affect instance availability. Build the graph-wide
  instance environment before checking constrained terms, while retaining the
  per-module purity invariant from R6. Do not simulate this with synthetic
  imports or import every module into every module.

### V1 acceptance

- Migrate Prelude, std, examples, tutorial code, fixtures, snapshots, formatter
  expectations, and editor grammar to the final syntax in one task.
- Prove all import forms, operator renames, data opacity/opening, class closure,
  package-internal access, module-private refusal, cross-package refusal,
  re-export closure, ambiguity, and malformed/duplicate directives.
- Prove graph-wide instances with an instance-only module that is never imported
  by the consumer, and prove orphan/overlap errors independent of module order.
- Hover, definition, references, completion, semantic tokens, rename, and
  formatter round-trip use the final directive and entity spans. Renaming cannot
  bypass package read-only semantics or rewrite a dependency's export list.
- Shipped and embedded Prelude/std APIs are identical. No module helper or
  representation constructor appears in an external API snapshot unless it is
  deliberately exported.

## V2 Complete total strict foundations

V2 establishes the vocabulary that every practical subsystem in V3 consumes.
It is a single public-contract migration, but implementation can proceed in
small internal slices while keeping one final surface.

### Entry correction: order-flexible module headers (owner-added)

- Accept `import`, `export`, `private`, and `reexport` in any order in the
  initial module-header region. Existing directive-first source and the more
  ergonomic imports-first source are equally valid.
- Preserve header-item source order in the CST and formatter. Formatting
  normalizes syntax and spacing but never moves an item across another header
  item, and always leaves one blank line before the first declaration.
- Once the first ordinary declaration begins, any later header item is a
  precise parse error. Placement never creates a lexical export/import scope.
- Retain the existing aggregated surface AST and resolver semantics; this is a
  syntax/formatting correction, not a second module model.
- Prove alternating header groups, attached and trailing comments, CST
  round-trip, formatter idempotence, both legacy and imports-first layouts, and
  the post-declaration error boundary before beginning the library migration.

### Total Prelude and algebra

- Keep `Eq -> PartialOrd -> Ord`, `Num -> Fractional`, `Semigroup -> Monoid`,
  `Functor -> Applicative -> Monad`, and `Show`. Add only `Foldable`,
  `Traversable`, and `Hashable` where their laws and useful instances
  are explicit.
- Keep Haskell-style public vocabulary: `Show`/`show`, `Either`/`Left`/`Right`,
  and `Hashable`/`hashWithSalt`. Do not duplicate these concepts with
  Rust-shaped `Display`, `Result`, `Ok`, or `Err` names. `show` is suitable for
  structural values and public errors, whose output is deterministic and
  useful to people rather than an unstable host debug dump.
- Canonical empty/index/head/parse/decode operations return `Maybe` or `Either`.
  An explicit `expect` converts absence or failure to a defect when the caller
  states that invariant; there are no partial aliases with innocuous names.
- `Either` is fail-fast. Accumulating validation uses an explicit `Validation`
  type. Algebraically different behavior uses explicit wrappers such as `Sum`,
  `Product`, and `ZipList`; do not give `Int` an arbitrary `Monoid`.
- `IO`'s applicative sequencing is deterministic and sequential. Concurrency is
  always requested through structured concurrency functions, never hidden in a
  class instance.
- Do not add `Read`, `MonadFail`, `MonadIO`, `Ord Float`, ambiguous numeric
  defaulting, orphan instances, or overlapping instances.

### Errors and strong domain types

- Replace the growing operation-constructor `IOError` surface with a stable
  `IOError`/`IOErrorKind` boundary and domain errors such as `FsError`,
  `HttpError`, `ProcessError`, and `NetError`. Domain errors may wrap host
  context and add policy failures such as invalid URLs, response limits, or
  decoding failures.
- Every public error implements `Show`; applications do not hand-write
  exhaustive renderers for std errors. Structured concurrency errors preserve
  whether infrastructure or worker work failed and preserve the worker's error
  type instead of forcing `IOError`.
- Add opaque validated `Path`, `Duration`, `Instant`, `Url`, `Status`, `Header`,
  `Port`, `Process`, and `ExitCode` types where the domain has invariants. Use
  immutable transformations and small request/config records when positional
  strings and integers would be ambiguous.
- Keep future `BigInt` addable: numeric classes remain representation-neutral,
  exact JSON numbers remain exact, integer conversions state overflow, and no
  serialized or hashing contract assumes `Int` is the only integral type.

### Strict data and streaming

- Strict `List` is for finite linked sequences. Its public transformations and
  folds are stack-safe for user-sized finite input wherever their asymptotic
  contract permits it; there is one strict left fold rather than Haskell's
  `foldl`/`foldl'` split. Infinite or incremental values use `Stream`.
- `String` is valid Unicode text and `Bytes` is arbitrary binary data. Encoding
  and decoding are explicit; invalid UTF-8 returns `Either`, with a separately
  named replacement decoder. APIs state whether indices/counts use bytes,
  Unicode scalar values, or grapheme clusters.
- Text and byte scanning operates on packed representations. `TextBuilder` and
  `BytesBuilder` provide linear construction without repeated concatenation.
- Introduce one strict, pull-based `Stream scope e a` protocol shared by files,
  handles, HTTP bodies, process pipes, sockets, directory walks, and parser
  feeds. `next` produces done or one value plus the remaining stream inside
  `IO e`.
- Resource-producing stream scopes use Solveig's existing higher-rank types:
  a `forall scope` callback prevents a stream from escaping the resource that
  owns it. The same scope owns cleanup under success, typed failure, defect, and
  interruption. No second callback-stream or lazy-list protocol survives.
- The common stream algebra includes mapping, filtering, taking, chunking,
  folding, iteration, bounded collection, and error mapping. Combinators state
  whether they preserve order, bound buffering, and close upstream early.

### Collections

- Complete concrete, opaque `Vector`, ordered `Map`/`Set`, `Queue`, and
  persistent `HashMap`/`HashSet` APIs with consistent construction, lookup,
  update, removal, traversal, conversion, display, and lawful instances.
- Retain the measured AVL sequence/map and two-list queue representations until
  a focused benchmark justifies replacement. Implement hash collections as a
  persistent hash-array-mapped trie only after `Eq`/`Hashable` coherence is tested.
- Equal values must hash equally. Hash iteration has a documented deterministic
  contract or is explicitly converted/sorted before user-visible output;
  compiler-internal randomized hashing must not leak into language results.
- Complexity and allocation behavior are part of every collection's public
  documentation and are backed by model-based tests against simple reference
  representations.

### V2 acceptance

- Law tests cover every shipped class instance. Stack stress covers finite List
  and traversal operations without depending on the native Rust stack.
- Text tests cover invalid UTF-8, scalar/byte/grapheme boundaries, builders, and
  large packed scans. Stream tests cover early close, typed failure, defects,
  interruption, bounded buffering, and an attempted scope escape rejected by
  the checker.
- Collection property/model tests cover persistence, ordering, collision-heavy
  hashing, equality/hash coherence, complexity-sensitive cases, and deterministic
  rendering. Focused benchmarks justify any representation changed in V2.

## V3 Complete the practical library

V3 builds every outside-world subsystem on V2's domain types, errors, builders,
and scoped streams. Whole-input convenience functions and incremental APIs are
two views of the same implementation rather than unrelated stacks.

### Filesystem, process, time, and randomness

- `std.path` owns platform-aware path construction, joining, parent/name/
  extension operations, normalization rules, and explicit conversion to text.
  Paths are not aliases for `String`.
- `std.fs` provides concise strict reads/writes for ordinary trusted files,
  explicit bounded variants, atomic replacement where promised, metadata,
  directory traversal, and scoped byte/text/line streams. Text decoding errors
  remain distinct from host failures.
- `std.process` uses a typed command value with arguments, cwd, environment,
  stdin policy, and capture/stream choices. Direct children are always reaped;
  cancellation and timeout close pipes and terminate according to the documented
  policy. Stdout/stderr are concurrently drainable scoped streams.
- `Duration`, monotonic `Instant`, wall-clock time, sleep/timeout, deterministic
  pseudorandom generators, and cryptographic host randomness remain distinct.
  Units and determinism are encoded in names and types rather than bare `Int`s.

### Concurrency and testing

- Structured concurrency is the primary API. Raw spawning remains explicitly
  low-level. Scoped thread/pool functions document ownership, cancellation,
  result order, completion order, cleanup, and bounded concurrency.
- Bounded traversal is generic over worker error types and does not hard-code
  `Task`/`IOError`. Ordered and completion-order results have distinct names and
  tests. Backpressure uses existing channels rather than a second queue runtime.
- `std.testing` provides assertions, equality/difference reporting, property
  checks, deterministic generators, and resource-aware test helpers through the
  existing project runner. It does not add global test registration or a second
  execution architecture.

### Parser and JSON

- Preserve the generic `Parser input customError value` engine and consumption,
  commitment, streaming, and custom-error semantics established in U3. Add
  ergonomic text, bytes, token-list, and scoped-stream facades so ordinary
  grammars do not repeat `InputOps` plumbing.
- Provide symmetric `Encoder a` and `Decoder e a` values for JSON, combinators
  for required/optional object fields, arrays, tagged variants, path-aware
  errors, defaults only when explicitly requested, and exact-number conversion.
  Decoding requested values remains able to avoid constructing a complete JSON
  tree.
- Parser/JSON builders and streams use the shared V2 protocols. There is no
  JSON-specific input stream, text builder, or unrelated error display path.

### HTTP and networking

- High-level HTTP remains pleasant: common requests require a URL and optional
  request transformations rather than mandatory size arguments. Safe defaults
  bound headers, redirects, time, and buffered bodies; `*With` APIs customize
  policy, and scoped response streams handle large bodies.
- Request/response bodies support strict text/bytes, builders, files, and scoped
  streams with documented replay/redirect behavior. Connections and response
  bodies close deterministically under success, errors, defects, cancellation,
  timeouts, and early consumer termination.
- Retain maintained verified TLS and HTTP framing rather than reimplementing
  security protocols. Add connection pooling only with explicit ownership,
  bounded idle state, cleanup, and measurement.
- Complete practical TCP plus DNS, TLS, UDP, and streaming subprocess/network
  gaps using the same `NetError`, `Duration`, `Bytes`, and scoped stream model.
  Host readiness remains off the green-thread scheduler and no async runtime is
  introduced.

### V3 acceptance

- Hermetic applications cover large-file transformation, bounded subprocess
  pipelines, parser/JSON codecs, streamed HTTP upload/download, DNS/TLS/TCP/UDP,
  structured cancellation, timeouts, and typed domain-error recovery.
- Correctness fixtures force partial reads/writes, awkward parser boundaries,
  early stream termination, invalid encodings, redirect/body limits, child
  failure, cancellation, and resource cleanup. No test needs public internet.
- Focused IO benchmarks compare sequential and bounded-concurrent workloads on
  controlled local fixtures, measuring throughput, latency, allocation, open
  resources, and correctness rather than claiming speed from wall time alone.

## V4 Complete migration, documentation, and phase gate

- Remove every obsolete, duplicated, partial, representation-leaking, or
  operation-constructor-error API superseded by V1–V3. A repository-wide API
  audit must explain every remaining Prelude/std export.
- Migrate all shipped libraries, examples, tutorial-owned programs, benchmark
  packages, fixtures, snapshots, and IDE expectations to the final surface.
  The showcase applications stay outside correctness tests when they require
  live services.
- Rewrite README, tutorial chapters, module docs, package/module documentation,
  error/resource/concurrency/network guides, and examples for first-time users.
  Documentation describes only implemented behavior and executes every
  hermetic code sample independently of the examples directory.
- Run class-law tests, collection and stream model tests, compiler stack stress,
  deterministic concurrency/cancellation tests, resource-leak checks, VM GC
  stress, formatter corpus/generation gates, LSP API tests, and all starter
  prompt workspace gates.
- Run the complete benchmark suite once at phase exit plus focused IO and
  collection baselines required by V2/V3. Record machine, inputs, variance,
  correctness checks, allocation/resource counts, and honest comparisons.
- Confirm shipped and embedded Prelude/std snapshots are identical and that a
  dependency package sees exactly the public APIs promised by its export lists.

## Phase exit criteria

- Module APIs have deterministic package-internal, module-private, and external
  views; imports and re-exports are precise; data abstraction and instance
  coherence are enforced across the complete package graph.
- Prelude is total, strict, small, and law-tested. Text, bytes, streams, errors,
  domain types, builders, and collections form one documented foundation.
- Filesystem, process, parser, JSON, HTTP, TLS, DNS, TCP, UDP, concurrency,
  randomness, time, and testing use that foundation with concise ordinary paths
  and explicit advanced policy.
- No user-facing operation requires arbitrary size limits for an ordinary
  trusted file or request; no unbounded or externally controlled input is
  falsely presented as resource-bounded.
- All correctness, editor, formatter, runtime, GC, documentation, resource, and
  selective performance gates are green with no compatibility API beside the
  final one.
