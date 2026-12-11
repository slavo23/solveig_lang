# THEORY.md — Required references per topic

Rule (from PLAN_OVERVIEW.md): for anything algorithmic, implement what the
named reference says. If existing Solveig code disagrees with the reference,
the reference wins unless a DECISIONS.md entry says otherwise. When a task
touches a topic below, (re)read the reference FIRST and cite it in code
comments at the relevant function (`// Following DK 2013, Fig. 9 <:∀L`).

## DK bidirectional typing with higher-rank polymorphism (Phases B, C)
- Dunfield & Krishnaswami, "Complete and Easy Bidirectional Typechecking for
  Higher-Rank Polymorphism", ICFP 2013 (arXiv:1306.6032). THE reference for
  the ordered context, instantiation judgments (InstL/InstR), subtyping
  (<:∀L/<:∀R), and check/infer/apply modes. Solveig's
  `solve_subtype_inner`, `instantiate_left/right`, `Context` correspond to
  its Figures 9–11 — keep that correspondence explicit.
- Peyton Jones, Vytiniotis, Weirich, Shields, "Practical type inference for
  arbitrary-rank types", JFP 2007. For the sigma/rho stratification used in
  B2 (where contexts may sit under foralls) and for deep-vs-shallow
  instantiation decisions. Solveig follows its sigma-type discipline;
  subsumption remains DK-style.

## Qualified types & typeclasses with evidence (Phases B2, C, D5)
- Wadler & Blott, "How to make ad-hoc polymorphism less ad hoc", POPL 1989.
  Conceptual grounding for dictionary translation.
- Mark P. Jones, "Typing Haskell in Haskell" (THIH), Haskell Workshop 1999.
  The reference for: predicate entailment (`entail`, `byInst`, superclass
  closure `bySuper`), instance matching by one-way matching (not
  unification), context reduction. C1's solver mirrors THIH's structure with
  evidence attached to each derivation step.
- typechecker-zoo `type-classes` crate + book chapters
  (https://sdiehl.github.io/typechecker-zoo/type-classes/overview.html,
  https://github.com/sdiehl/typechecker-zoo/tree/main/type-classes):
  reference IMPLEMENTATION for dictionary elaboration shape (dict values,
  dict params for contexts, single-param classes, superclasses as dict
  fields, default methods). Read its elaboration chapter before C2/C3.
- Coherence background (no implementation): "Type classes: an exploration of
  the design space" (Peyton Jones, Jones, Meijer, 1997) — for
  overlap/orphan decisions in C1/C6.

## Pattern matching exhaustiveness & redundancy (Phase B5)
- Luc Maranget, "Warnings for pattern matching", JFP 2007. Solveig's
  usefulness algorithm already follows it; B5's redundancy check is its
  Section on unused clauses (arm i redundant ⟺ row i not useful vs rows
  0..i). Witness construction for missing patterns per its default-matrix
  treatment. typechecker-zoo system-f-omega's coverage checker is the
  SIMPLER baseline — Solveig intentionally exceeds it; do not regress to it.
- (Future, not now: Graf, Peyton Jones, "Lower Your Guards" for guards.)

## Kind inference (existing, Phase B1 touches)
- Standard HM unification at the kind level with defaulting to `*`;
  "Typing Haskell in Haskell" §11 / Haskell 2010 Report §4.6 (kind
  inference for data/class declarations). Solveig's
  data_kind_infer/signature_infer already follow this; keep defaulting
  behavior identical when converting Kind::Var(String) → Kind::Meta(id).

## Fixity resolution (Phase D4)
- Haskell 2010 Language Report: §4.4.2 (fixity declarations), §2.4 (operator
  lexemes/reserved), §10.6 (the fixity resolution algorithm — implement this
  algorithm as given, including the same-precedence-mixed-associativity
  error and unary minus handling).

## Monadic IO (Phase D6)
- Peyton Jones, "Tackling the Awkward Squad" (2001), §2: the operational
  reading of IO as world-passing/thunks and why bind/pure sequencing is the
  runtime contract. Solveig implements the "IO as unit-closure" operational
  model; the paper is the semantic sanity check (ordering, no re-execution
  of performed actions unless the closure is re-run).
- GHC `GHC.Clock` documents monotonic nanoseconds from an unspecified origin;
  `Data.Time.Clock.System` documents system time relative to the 1970 Unix
  epoch. These are the semantic references for L4's duration clock versus
  calendar clock distinction:
  https://downloads.haskell.org/ghc/9.10.1-rc1/docs/libraries/base-4.20.0.0-d5ec/GHC-Clock.html
  and
  https://downloads.haskell.org/ghc/9.14.0.20251128/docs/libraries/time-1.15-d9e1/Data-Time-Clock-System.html.

## ANF (Phase E1)
- Flanagan, Sabry, Duba, Felleisen, "The Essence of Compiling with
  Continuations", PLDI 1993. Defines A-normal form and the transformation;
  implement the standard `normalize`/`normalize-name` recursion. Preserve
  tail positions (the tail-call golden test guards this).

## Currying/closures/PAPs at runtime (Phase E2; VM already conforms)
- Marlow & Peyton Jones, "Making a fast curry: push/enter vs eval/apply",
  ICFP 2004. Both Solveig backends use EVAL/APPLY (the VM's CallN +
  PartialApp logic is eval/apply). The Cranelift runtime's generic-apply
  must implement the same semantics so backends agree.

## Cranelift (Phase E2)
- Cranelift docs & `cranelift-jit`/`cranelift-module` examples (bytecodealliance
  repo). typechecker-zoo system-f-omega "Code Generation" chapter
  (https://sdiehl.github.io/typechecker-zoo/system-f-omega/code-generation.html)
  as the small-scale worked example of erasure → closure conversion →
  Cranelift for exactly this kind of language.

## GC (Phase E3)
- Shadow-stack precise rooting: the classic technique described in LLVM's GC
  docs ("shadow stack" strategy) — generated code maintains an explicit
  linked frame of roots. Mark-sweep itself: port the VM heap's existing
  logic; Jones, Hosking, Moss "The Garbage Collection Handbook" ch. 2–4 for
  reference if questions arise.

## Perceus (documented future only, E5)
- Reinking, Xie, de Moura, Leijen, "Perceus: Garbage Free Reference Counting
  with Reuse", PLDI 2021. Notes doc only; no implementation.

## String interning / sessions (Phase A)
- rustc dev guide chapters on `Symbol`/string interning and `SourceMap`/
  `Span` (rustc-dev-guide.rust-lang.org) — the architectural pattern Phase A
  copies at small scale. The `lasso` crate docs if chosen.

## Diagnostics / LSP (Phases A, F)
- ariadne crate docs (0.6). LSP 3.17 specification (diagnostics,
  publishDiagnostics, hover, definition; UTF-16 position encoding — read the
  "Position" section carefully). tower-lsp docs.

---

# v2 additions (2026-07-28) — runtime, concurrency, LSP

Phase E (Cranelift/ANF/Perceus) is cancelled; its references above are
historical. The sections below are binding for Phases G–L. Same rule as the
rest of this file: read the reference before implementing, cite it in a comment
at the implementing function, and do not invent algorithms.

## Identity, interning, sessions (Phase G)
- rustc dev guide, chapters on `Symbol`/interning and `SourceMap`/`Span`
  (rustc-dev-guide.rust-lang.org). Solveig's design mirrors this at small
  scale. Key point for G1/G2: identity is an opaque index; *names are a side
  table*; nothing is global.
- For why bit-packed identities are a mistake, no citation is needed — the
  concrete failure is documented in SOLVEIG_REVIEW_2.md §2.1.

## Language Server Protocol (Phase H)
- LSP 3.17 specification. Read carefully: "Text Documents" (synchronization
  kinds), "Position" (**UTF-16 code units by default**, and the
  `positionEncoding` negotiation added in 3.17), `publishDiagnostics`,
  `hover`, `definition`, `references`, `documentSymbol`, `completion`,
  `codeAction`.
- `tower-lsp` documentation for the server scaffolding and async model.

## Virtual machine core (Phase I)
- Marlow & Peyton Jones, "Making a fast curry: push/enter vs eval/apply"
  (ICFP 2004). Solveig already uses eval/apply; keep it.
- The AOSA chapter on GHC, "The Runtime System"
  (`https://aosabook.org/en/v2/ghc.html`): green threads, why **allocation
  sites are the natural safe points**, and how little state a context switch
  must save when switches only happen at safe points. This is the model
  Solveig's preemption follows.
- GHC's `rts/Schedule.c` header comment enumerating why a thread returns to the
  scheduler (out of heap, timer expiry, blocked, finished, stack overflow).
  Solveig's `StepOutcome` mirrors this list deliberately.
- Flanagan, Sabry, Duba, Felleisen, "The Essence of Compiling with
  Continuations" (PLDI 1993) — only if the owner later revives ANF. Not
  required for Phases G–L.

## Bytecode verification (HARDEN-001)
- Kildall, "A Unified Approach to Global Program Optimization" (POPL 1973),
  for the finite control-flow worklist and fixed-point discipline used by the
  operand-stack verifier.
- Java Virtual Machine Specification, Java SE 25, §4.10.2, "Verification by
  Type Inference", especially consistent operand stacks at control-flow joins
  and instruction preconditions. Solveig applies that structural discipline to
  exact stack heights; its erased bytecode does not attempt JVM-style value-type
  propagation, so dispatch checks dynamic value shapes.

## Concurrency (Phases I–J)
- Peyton Jones, Gordon, Finne, "Concurrent Haskell" (POPL 1996). The
  `forkIO`/`MVar` design, and why one blocking primitive plus library code
  suffices. Solveig substitutes typed channels for `MVar` as the primitive
  (locked decision 14) and derives `MVar` in the prelude.
- Marlow, Peyton Jones, Moran, Reppy, "Asynchronous Exceptions in Haskell"
  (PLDI 2001). **Required before J4.** Where async delivery is legal, what
  `mask` is for, and why `bracket` is unsafe without it.
- Peyton Jones, Reid, Hoare, Marlow, Henderson, "A semantics for imprecise
  exceptions" (PLDI 1999). Background for J3's treatment of errors raised by
  pure code versus `throwIO`.
- `Control.Exception` and `Control.Concurrent.Async` API documentation — the
  shapes J3 and J5 mirror (`try`, `bracket`, `finally`; `race`,
  `concurrently`, `withAsync`).
- Harris, Marlow, Peyton Jones, Herlihy, "Composable Memory Transactions"
  (PPoPP 2005) — **context only**; STM is out of scope (decision 18).

## Parallelism and garbage collection (Phase K)
- Marlow, Peyton Jones, Singh, "Runtime Support for Multicore Haskell"
  (ICFP 2009). The capability model, work stealing, and the interaction
  between scheduling and GC. This is the primary reference for the whole phase.
- Marlow, Harris, James, Peyton Jones, "Parallel Generational-Copying Garbage
  Collection with a Block-Structured Heap" (ISMM 2008). The block/nursery
  structure K1 imitates (Solveig stays mark-sweep and non-generational at
  first; take the block structure, not the copying collector).
- Jones, Hosking, Moss, "The Garbage Collection Handbook", ch. 2–4 (mark-sweep
  fundamentals) and ch. 13–14 (stop-the-world rendezvous, parallel marking).
- On blackholing shared thunks under parallel evaluation: the multicore Haskell
  paper above, §"Thunks and blackholes". Getting the failure case right (a
  thread dying while owning a blackhole) is a documented hazard, not an
  afterthought.

## IO (Phase L)
- Peyton Jones, "Tackling the Awkward Squad" (2001), §2–§5: the operational
  reading of IO, exceptions in IO, and concurrency. Still the best single
  overview of the model Solveig is implementing.
- `System.IO` documentation for handle semantics, buffering modes, and the
  precise meaning of each operation; `System.Directory`/`System.Process` for
  the filesystem and subprocess surface. Mirror the semantics, simplify the
  API.
- For the PRNG in L4: pick a published algorithm (SplitMix64 — Steele, Lea,
  Flood, "Fast splittable pseudorandom number generators", OOPSLA 2014; or
  PCG — O'Neill 2014) and cite it. Do not invent a generator and do not imply
  cryptographic strength.
- L4 selects SplitMix64's one-word `mix64`/golden-gamma transition from
  Steele, Lea, and Flood, Fig. 16–17:
  <https://gee.cs.oswego.edu/dl/papers/oopsla14.pdf>. Inclusive bounded draws
  use Lemire's multiply-high rejection method rather than modulo reduction:
  <https://arxiv.org/abs/1805.10941>.

## Persistent collections (Phase U)
- Adelson-Velsky and Landis, "An algorithm for the organization of
  information" (1962), for height-balanced search and sequence trees. Map and
  Vector retain cached height and size and repair one changed spine with the
  standard single or double rotations.
- Okasaki, *Purely Functional Data Structures* (1998), §5.2, for the
  two-list FIFO queue and its amortized constant-time enqueue/dequeue argument.

## Parser combinators (Phase U)
- Hutton and Meijer, "Monadic Parser Combinators" (1996), for the small
  compositional parser algebra and derivation of sequencing, choice, and
  repetition.
- Leijen and Meijer, "Parsec: Direct Style Monadic Parser Combinators for the
  Real World" (2001), for the consumed/empty result distinction, controlled
  backtracking, labels, and positioned error merging. Solveig's public parser
  library follows these semantics without depending on the compiler parser.
- Willis, Wu, and Pickering, "Staged Selective Parser Combinators" (ICFP
  2020), for preserving analyzable static parser structure and treating
  monadic bind as a dynamic optimization boundary. U3 keeps `Parser`'s public
  representation behind its combinator API so static regions can be optimized
  later without changing grammars; it does not add a staging compiler in U3.
- Winnow's `Backtrack`/`Cut`/`Incomplete` error modes and partial-stream model
  are the reference for explicit commitment and pure externally-fed streaming.
  Solveig additionally retains Parsec's furthest-position expected-set merge.
- Langdale and Lemire, "Parsing Gigabytes of JSON per Second" (VLDB Journal
  2019), and Keiser and Lemire, "On-Demand JSON: A Better Way to Parse
  Documents?" (Software: Practice and Experience 2024), for separating bulk
  structural scanning from allocation and value conversion. U3 adopts the
  boundary, not a speculative SIMD/tape implementation in the VM.
- RFC 8259 is the correctness contract for JSON grammar, UTF-8, escapes,
  numbers, object-name interoperability, and complete-document validation.


---

# v3 additions and corrections (2026-07-28)

Phase K (shared-heap parallelism) is cancelled, so its references above are
historical — keep them only if PARALLELISM_NOTE.md's options are ever revisited.
The sections below are binding for Phases M, H, I, N, P, J, L and O.

## Lossless concrete syntax trees (Phase H part 1)
- rust-analyzer's architecture documentation and its `rowan` design notes
  (`rust-analyzer.github.io/book/contributing/architecture.html`) — the source
  of the event-emitting-parser pattern Solveig copies: the parser emits
  `StartNode`/`Token`/`FinishNode`/`Error` events and a builder assembles the
  tree, so parsing logic and error recovery are unchanged.
  **Solveig deliberately diverges in two ways**, and both are locked decisions:
  no `rowan` (hand-rolled tree, decision 21) and the AST is *owned*, not a view
  over the CST, because fixity resolution reshapes `OpSeq` into a tree that the
  CST does not have.
- On layout-sensitive languages in a lossless tree: synthetic layout tokens are
  zero-width and excluded from text reconstruction while included in structure.
  The Haskell 2010 Report §10.3 defines the layout algorithm Solveig's `do`
  blocks follow.

## Pretty-printing and formatting (H24)
- Wadler, "A prettier printer" (1998) for the combinator algebra; Lindig,
  "Strictly Pretty" (2000) for the strict-language rendering that Solveig
  needs. Style reference: fourmolu's defaults, not its configurability.

## Generational garbage collection (I3, I4)
- Appel, "Simple generational garbage collection and fast allocation" (1989) —
  the bump-allocated nursery and copying minor collection Solveig implements.
- Jones, Hosking, Moss, *The Garbage Collection Handbook*: ch. 2–4
  (mark-sweep, copying), ch. 5 (generational), ch. 9 (write barriers and
  remembered sets). Read ch. 9 before deciding the barrier set — Solveig needs
  barriers only on genuinely mutable operations, which is a short and
  enumerable list, and that list is a correctness artifact in `docs/vm.md`.
- The AOSA chapter on GHC's runtime (`aosabook.org/en/v2/ghc.html`) for why
  allocation sites are the natural safe points, and the trick of forcing the
  allocation check to fail in order to preempt.
- Forwarding pointers in the moved object's header: standard, described in the
  Handbook ch. 4.

## Continuations and the interpreter loop (I1)
- Marlow & Peyton Jones, "Making a fast curry: push/enter vs eval/apply"
  (ICFP 2004) — Solveig uses eval/apply and must keep doing so.
- GHC's `rts/Schedule.c` header comment enumerating why a thread returns to the
  scheduler (out of heap, timer, blocked, finished, stack overflow); Solveig's
  `StepOutcome` mirrors it.
- Background on why one continuation stack subsumes threads, exceptions and
  cancellation: the effect-handler literature (Koka, OCaml 5 effects) makes the
  same observation. Solveig takes the runtime insight without adopting effect
  types — decision 28 forbids user-facing effect handlers.

## Bifunctor IO and error channels (Phase P)
- Peyton Jones, "Tackling the Awkward Squad" (2001), §2–§5 — the operational
  reading of IO, exceptions and concurrency.
- ZIO's three-channel model (typed errors / defects / interruption) as the
  conceptual reference for decision 24. Solveig has no existential types, so
  the error type is a closed ADT rather than an extensible hierarchy.
- Peyton Jones, Reid, Hoare, Marlow, Henderson, "A semantics for imprecise
  exceptions" (PLDI 1999) — background for why defects raised by pure code
  behave differently from typed errors.

## Concurrency (Phase J)
- Peyton Jones, Gordon, Finne, "Concurrent Haskell" (POPL 1996).
- Marlow, Peyton Jones, Moran, Reppy, "Asynchronous Exceptions in Haskell"
  (PLDI 2001) — **required reading before J2.** Where delivery is legal, what
  `mask` is for, and why `bracket` is unsafe without it.
- `Control.Concurrent.Async` for the shapes of `race`, `concurrently`,
  `withAsync`.

## Performance (Phase O)
- Ierusalimschy, de Figueiredo, Celes, "The Implementation of Lua 5.0" — the
  register-machine rationale and measured gains, relevant to O6.
- Ertl & Gregg on superinstructions and dispatch techniques, for O5.
- On dictionary specialization: the GHC specialization/inlining literature.
  Solveig's version is far simpler because Phase C already computes concrete
  evidence trees at compile time; O2 is a lowering rule, not an analysis.


---

# v4 additions (2026-07-30)

Register machine and ANF are cancelled (DECISIONS #62), so those references are
historical. New required reading below.

## Predicate splitting and constrained generalization (Phase R task R1)
- Mark P. Jones, "Typing Haskell in Haskell" (1999), **§7.4–7.5 `split`** — the
  authoritative description of partitioning inferred predicates into deferred
  and retained, and of the ambiguity check. This is the missing step in
  Solveig's inference; read it before writing R1 and cite it at the function.
  Note Solveig deliberately omits THIH's *defaulting* (locked decision 34):
  ambiguity is always a user-resolved error.
- Wadler & Blott (POPL 1989) for why retained predicates become dictionary
  parameters, and Peyton Jones et al., "Practical type inference for
  arbitrary-rank types" (JFP 2007) for how generalization interacts with the
  sigma/rho stratification Solveig already uses.
- **Do not** replace the ordered DK context with a unification table. Ordering
  is load-bearing: an existential may only be solved to a type whose variables
  appear earlier in the context, which is what makes higher-rank subtyping
  sound. Union-find has no notion of scope. Kind inference is the only place
  textbook HM unification is correct (task R7).

## CST trivia and comment attachment (Phase R tasks R3–R4)
- rust-analyzer's syntax crate, specifically its `n_attached_trivias` logic:
  when a node finishes, decide by newline-counting how many trailing trivia
  tokens belong to it, and attach leading comments to the node that follows.
  Solveig's current attachment is positional accident; this makes it explicit.
- On node spans: compute from meaningful tokens only, so leading whitespace is
  never inside a leaf node's span. This is what makes position resolution and
  parent-level layout control possible.

## Pretty-printing (Phase T)
- Wadler, "A prettier printer" (1998) for the combinator algebra; Lindig,
  "Strictly Pretty" (2000) for the strict-language rendering. Use the `pretty`
  crate rather than reimplementing the fitting lookahead.
- Style reference: fourmolu's defaults (not its configurability). One option
  only: line width.

## Package model (Phase S)
- Cargo's manifest and workspace model as the shape to imitate at small scale:
  a manifest at the package root, path dependencies, the package name as the
  first namespace segment. Deliberately omitted: registry, semver resolution,
  lockfiles.
- On shipping library sources beside the binary: the search order
  (env override → relative to `current_exe` → embedded fallback) is the common
  pattern for self-contained toolchains; log the resolved path at startup,
  because a wrong `lib/` is otherwise a baffling failure.

## Module boundaries and coherent APIs (Phase V, V1)
- The Haskell 2010 Report, chapter 5, is the reference for entity-shaped
  import/export lists, qualified names, fixity closure, abstract data exports,
  name clashes, and the rule that instances are not ordinary import-list
  entities. Solveig deliberately changes the defaults: paths already provide
  module identity, imports are qualified by default, partial constructor lists
  and `hiding` are absent, and package-internal visibility is distinct from
  public export.
- The Rust Reference, "Visibility and privacy", is the reference for the useful
  three-level distinction behind Solveig's policy: defining scope, package
  scope (`pub(crate)`), and external public API. Solveig centralizes those
  choices in module directives rather than decorating each declaration.
- Instance coherence continues to follow Wadler and Blott's global dictionary
  interpretation plus Solveig's existing package-ownership rule. Read the
  Haskell 2010 Report §5.4 only for why instances are not selected like names;
  Solveig is stricter by rejecting orphans and overlap across the complete
  package graph.

## Strict streams, text, hashing, and protocols (Phase V, V2–V3)
- Launchbury and Peyton Jones, "Lazy Functional State Threads" (PLDI 1994), is
  the parametricity reference for the rank-2 scope token used to prevent a
  resource-backed stream from escaping its owner. Solveig applies the same
  encapsulation argument to strict IO resources rather than exposing state.
- Phil Bagwell, "Ideal Hash Trees" (2001), is the representation reference for
  persistent `HashMap`/`HashSet`. Equality/hash coherence and deterministic
  language-visible behavior remain Solveig API requirements, not properties to
  assume from the representation paper.
- Unicode Standard Annex #15 (Normalization), #29 (Text Segmentation), and the
  Unicode scalar-value definition are authoritative for text units. APIs must
  say bytes, scalar values, or grapheme clusters; implementation names such as
  Rust `char` do not define Solveig's user contract.
- RFC 9110 (HTTP semantics), RFC 9111 (caching), RFC 9112 (HTTP/1.1), RFC 9113
  (HTTP/2), RFC 768 (UDP), RFC 3986 (URIs), RFC 8446 (TLS 1.3), and the WHATWG
  URL Standard are the protocol references. Maintained host libraries own HTTP
  framing, TLS records and cryptography, and certificate verification; the OS
  owns TCP/UDP transport and platform trust policy. Solveig owns typed policy,
  datagram-boundary preservation, bounded plaintext flow, and resource scopes.
- Claessen and Hughes, "QuickCheck" (ICFP 2000), is the reference for class-law
  and model-based property tests. Deterministic generators and shrinking must
  remain explicit runtime values rather than global process state.
