# ARCHITECTURE.md — layer responsibilities and dependency rules

**Read this before writing any code, every session.** It is the answer to
"where does this go?", and it exists because that question was previously
answered by "wherever the caller already is", which turned `solveig-driver`
into a 10k-line crate holding orchestration, IDE analysis, builtin tables and
debug dumps at once.

The rule this document enforces: **every crate has one responsibility that can
be stated in one sentence, and a crate may only depend on crates strictly below
it.** If you cannot state which crate a new module belongs to using the
sentences below, that is a signal the module is doing two things — split it, or
stop and ask.

---

## 1. The layer stack

Read bottom-up. Each layer may use anything below it and nothing above it.

```
                       solveig            (CLI binary)
                     solveig-lsp          (LSP protocol adapter)
                          |
                     solveig-ide          (editor features, protocol-agnostic)
                       /      \
          solveig-driver        solveig-fmt (pure CST source formatting)
                |                    |
                          |
        +--------+--------+--------+--------+
        |        |        |        |        |
   solveig-  solveig- solveig- solveig- solveig-
   resolve    check    lower      vm     report
        |        |        |        |        |
        +--------+---+----+--------+--------+
                     |
                solveig-ast          (core language terms, types, tables)
                     |
              solveig-syntax         (lexer, parser, CST, surface AST)
                     |
               solveig-base          (Session, Names, spans, diagnostics)
```

`solveig-package` sits beside `solveig-base` (Phase S): it knows about
manifests and package layout and depends only on `solveig-base`.

## 2. One sentence per crate

Memorise these. They are the test for "does this belong here?".

**`solveig-base`** — owns compilation-wide identity and position:
`Session`, `Names`, `Symbol`, `FileId`, `SourceMap`, `TextRange`,
`Diagnostic`, `DiagnosticSink`. Knows nothing about Solveig's grammar or type
system. *No ariadne, no LSP types.*

**`solveig-syntax`** — turns text into a lossless CST and an owned surface AST.
Owns the lexer, the event-emitting parser, the CST arena, fixity resolution,
and CST→AST lowering. Knows nothing about name resolution or types. After the
Phase R repair it does **not** intern: the CST holds spans, not `Symbol`s.
Expression, pattern, and type parsing share one parser-owned recursive nesting
budget. Exceeding it is a recoverable source diagnostic, so no later recursive
compiler traversal receives a source tree deeper than the common frontend
boundary.

**`solveig-fmt`** — turns one lossless CST, or one structurally selected CST
subtree, into canonical Solveig source text. Depends only on `solveig-syntax`
and the approved pretty-printing combinators; knows nothing about projects,
filesystems, packages, compiler semantics, or editor protocols.

**`solveig-ast`** — the core language: `Ty`, `Kind`, `Term`, `Pattern`,
`Scheme`, `Predicate`, `Ev`, and the `TyCon`/`Ctor`/`Class`/`Instance` tables
plus their id types. Pure data plus pretty-printing. **No passes live here.**

**`solveig-resolve`** — turns surface ASTs into resolved core ASTs: name
resolution, module graph, module APIs, import filtering. Owns `ResolveError`.

**`solveig-check`** — kind inference, bidirectional type checking, the evidence
solver, generalization, exhaustiveness, holes, the core linter. Owns
`TypeError` and `KindError`. Consumes resolved modules, produces checked
modules.

**`solveig-lower`** — core → IR → closure IR, including dictionary desugaring.
No type checking, no diagnostics beyond ICEs.

**`solveig-vm`** — bytecode, the interpreter, the heap and collector,
processes, the scheduler, builtins, host IO resources, readiness-driven socket
and client-TLS state, and structured program exit. It also owns runtime-local
clocks and explicit pseudorandom state. Owns `RuntimeError` and `ExitStatus`.
Knows nothing about source text beyond the span table it carries for error
reporting.

Its IO boundary follows Decision #180: embedding streams and ordinary blocking
requests cross to finite workers as owned `Send + 'static` data, so cancellation
may safely abandon a host call that has no portable cancellation primitive.
Standard input never shares an ordered output queue. Strict processes retain a
scoped terminate-and-reap worker; sockets and TLS retain their readiness-loop
cancellation. Every terminal main outcome first interrupts and drains live
siblings. No host worker may retain a VM value, heap reference, or caller
borrow.

Its green-thread lifecycle follows Decision #181: monotonic `ProcessId` values
are separate from reusable scheduler storage slots. New processes allocate
their execution vectors lazily, terminal non-main processes are retired after
their outcome is handled, and stale `ThreadId` values are harmless. Spawn is
the single admission boundary for the live-process and accounted
scheduler-storage limits; exhaustion is delivered through the existing defect
unwind rather than a second scheduler or allocator.

Its resource domains follow Decision #182. The heap owns one logical byte
charge for every live object and its variable-size side storage; promotion
transfers that charge rather than duplicating it. Scheduler storage remains a
separate deterministic admission budget. Host IO requests retain ownership of
bounded buffers, handles, and tasks until lifecycle cleanup or transfer into a
managed value, so host storage is neither hidden inside the managed budget nor
charged twice. Decision #185 separates monotonic 64-bit host identities from
live-only ordered maps: closing a handle, socket, HTTP upload, or scoped child
removes all per-resource routing and descriptive metadata, while a stale id
remains a harmless miss. A cancelled acquisition that completed on a worker is
closed before its unclaimed route is discarded.

**`solveig-report`** — renders `Diagnostic` values to a terminal via ariadne.
The only crate that may depend on ariadne.

**`solveig-driver`** — **orchestration only.** Loads a project, runs passes in
dependency order, owns the incremental cache, retains checked artifacts, and
exposes them. It answers "what is the state of this project?" It does **not**
answer questions about positions, types-at-a-point, or editor features.

**`solveig-ide`** — editor features computed from retained artifacts, expressed
in protocol-agnostic types: hover, navigation, completion, semantic tokens,
inlay hints, code actions, folding, signature help, rename, and formatting
edits. Depends on the driver and the pure formatter; knows nothing about LSP or
JSON.

**`solveig-lsp`** — protocol adapter: JSON-RPC lifecycle, document sync,
`solveig-ide` types → `lsp-types`, position encoding negotiation. Contains **no
language knowledge**. If you find yourself computing something about Solveig
here, it belongs in `solveig-ide`.

The current-thread protocol loop owns only lightweight document inputs and
completed immutable snapshots. Mutable `Compilation`s live in one off-thread
compiler lane behind a single admission permit. A monotonic revision cancels
obsolete work cooperatively at driver-owned frontend boundaries; only the
current revision may replace a snapshot or publish diagnostics. Editor requests
continue to read the last completed snapshot while a check is active.
Compiler workspaces also rebuild after exceeding 32,768 interned symbols. The
rebuild reapplies current overlays and releases identifiers retained only by superseded
edits; a currently active project may itself exceed that threshold and remains
supported, at the cost of rebuilding again before its next check.

**`solveig`** — the CLI: argument parsing, choosing what to run, rendering
diagnostics via `solveig-report`, and applying the VM's returned `ExitStatus` to
the host process. Thin.

**`xtask`** — repository-only orchestration for named validation tiers and the
version-controlled agent task state machine. It may invoke Cargo and Git,
validate planning state, generate current-task summaries, and record validation
evidence, but contains no compiler, runtime, fixture, assertion, or language
behavior and is never a production dependency.

Adversarial validation has two layers. The stable, deterministic `adversarial`
tier replays committed parser/bytecode corpora and fixed-seed VM state models,
including GC-stressed cancellation. Scheduled CI owns bounded libFuzzer,
AddressSanitizer, and Miri campaigns on their supported nightly Linux targets.
Raw malformed bytecode stops at the verifier boundary; only bytecode produced
by the checked source pipeline may enter the interpreter.

## 3. Hard dependency rules

- **No upward dependencies, ever.** `solveig-check` may not use
  `solveig-driver`; `solveig-ide` may not use `lsp-types`.
- **No sibling shortcuts.** `solveig-vm` may not call into `solveig-resolve`.
  If two siblings need to share something, it belongs in a lower layer.
- **Repository tools are outside the production layer stack.** They may invoke
  public package/test entry points but may not become dependencies of compiler,
  runtime, library, CLI, IDE, or LSP crates.
- **`solveig-base` has no Solveig-specific knowledge.** If you want to put
  `Predicate` or `SyntaxKind` there, you are about to make it a dumping ground.
- **Only `solveig-report` may render diagnostics and only `solveig-lsp` may
  render protocol values.** `solveig-fmt` exclusively renders canonical
  Solveig source; everything else produces structured values.
- **Only `solveig-driver` may touch the filesystem** (via `solveig-package`
  after Phase S). Passes receive text and `FileId`s.

## 4. The anti-dumpster test

Before adding a module or a public item, answer all three:

1. **Which one-sentence responsibility does it serve?** If the answer needs
   "and", it is two modules.
2. **Would this crate still make sense if the layer above disappeared?**
   IDE feature code in the driver fails this: the driver should be complete
   and useful with no editor at all.
3. **Am I putting it here because it belongs here, or because this is where my
   caller happens to live?** The second is how the previous driver bloat
   happened, one reasonable-looking file at a time.

Concrete history, so it is not repeated: `hover.rs`, `semantic_tokens.rs`,
`inlay_hints.rs`, `completion/`, `code_actions.rs`, `signature_help.rs`,
`navigation.rs`, `rename.rs` and 23 `Source*` types were all added to
`solveig-driver` because the `Compilation` type lived there. The layering was
right — those types are genuinely protocol-agnostic — but the crate was wrong.
Phase R extracts them into `solveig-ide`.

## 5. Data flow, and who owns what

```
text ──lex──> tokens(spans only) ──parse──> events ──build──> CST
CST ──lower──> surface AST (owned, each node carries CstId)
surface AST + module graph ──resolve──> resolved core AST + resolution table
resolved AST ──kind infer──> kinds ──check──> checked core AST (+ evidence)
checked AST ──lower──> IR ──closure convert──> closure IR ──emit──> bytecode
bytecode ──run──> Value
```

Retained by `Compilation` for the whole session: `Session` (interner, source
map, diagnostics), `Names`, per-module `CheckedModule`, the resolution table,
the CST per file, and the incremental cache. **These are the inputs to every
IDE feature.** An IDE feature that needs something not in this list is asking
for the wrong thing — either the artifact should be retained, or the feature
should be derived differently.

Invariant that makes lazy IDE features possible (Phase R): **a module's
checked artifacts must be a pure function of that module's source plus its
dependencies' APIs.** Today they are not, because `Names` is mutated
incrementally through checking. Fixing that is task R6 and it is a
prerequisite for computing hover or hints for one file without re-running the
project.

## 6. Position resolution — one path only

There is exactly one way to answer "what is at offset N in file F":

```
CST.token_at_offset(offset)         -> TokenId
CST.token_parent(token)             -> CstId
walk parents to nearest AST-bearing node
AstId -> retained typed artifact
```

**No feature may re-lex, construct a `Session`, or linear-scan span tables.**
Hover, navigation, completion, signature help, semantic tokens and selection
ranges all use this path. If it does not yield what a feature needs, the fix
is to record the missing link at lowering time (an `AstId` on the node), not
to add a second lookup strategy. Competing heuristics scored by priority are
how the previous hover implementation accumulated six guard predicates and a
per-request re-lex.

## 7. Error and diagnostic flow

Each pass owns a structured error enum. Errors convert to `Diagnostic` at the
pass boundary and go into the `Session`'s sink. Nothing renders. The driver
returns diagnostics; `solveig` renders them with `solveig-report`;
`solveig-lsp` converts them to protocol values.

Internal invariant violations are **ICEs**: use the `ice!` macro from
`solveig-base` (never a bare `panic!`), which prefixes the message and is the
single suppression point for `clippy::panic`. An ICE means "the compiler has a
bug", never "the user wrote something wrong".

## 8. When the architecture and a task disagree

Stop. Write an OPEN QUESTION in DECISIONS.md and ask. A task description that
seems to require an upward dependency, a second position-resolution path, or a
new home for IDE logic is either wrongly worded or the architecture needs a
deliberate amendment — and either way that is an owner decision, not a
judgement call to make mid-task.

## 9. Module visibility and library policy

Phase V preserves the existing layer responsibilities while adding explicit
language-level module boundaries:

- `solveig-syntax` owns only the lossless syntax and surface AST for `export`,
  `private`, `reexport`, and import entity forms.
- `solveig-resolve` is the sole authority for package-internal, module-private,
  and external API projections; import filtering and renaming; re-export
  closure; ambiguity; opaque constructors; and graph-wide instance ownership
  and coherence.
- `solveig-package` continues to own package identity and the dependency DAG.
  It does not inspect declarations or decide language visibility.
- `solveig-driver` orders and retains the APIs produced below it. It must not
  re-filter names, synthesize visibility imports, or own instance semantics.
- `solveig-ide` derives visibility-aware navigation and edits from retained CST
  and resolver facts. It does not implement a second name-access policy.
- `solveig-fmt` renders the directive CST structurally and knows no visibility
  semantics.
- `solveig-vm` owns host mechanisms, packed-data primitives,
  arbitrary-precision integer storage, and floating math primitives.
  `solveig-check` alone owns contextual literal selection and narrow numeric
  defaulting. Prelude and `std` own public policy, total wrappers, domain
  errors, stream combinators, codecs, and high-level resource APIs.

For every module the retained resolver artifact distinguishes the complete
local API from the public external projection. Sibling imports consult the
complete API minus module-private names; dependency imports consult only the
external projection. IDE display maps may retain hidden definitions for their
own source file, but completion and import suggestions must use the projection
appropriate to the requesting package.

The standard library has one implementation direction:

```
host mechanism / packed primitive (solveig-vm)
    -> typed low-level wrapper (prelude.prim or internal std module)
    -> domain type + error + scoped resource (std)
    -> concise convenience and compositional combinators (std)
```

No higher layer may bypass that direction to create a second host operation,
stream protocol, error formatter, path representation, or HTTP client policy.
