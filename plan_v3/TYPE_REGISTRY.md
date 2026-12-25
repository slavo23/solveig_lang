# TYPE_REGISTRY.md — the blessed type for each concept, per pipeline stage

Purpose: prevent the compiler from growing parallel types that mean the same
thing. CODE_GUIDE.md §7 is the rule; this file is the enforcement mechanism.

**Before defining any new `struct` or `enum` in the compiler or VM, look here.**
If a type for that concept exists at that stage, use it. If you are convinced a
new one is needed, add a row **in the same commit** stating the invariant that
distinguishes it from its neighbours. A row whose "distinguishing invariant"
column cannot be filled in honestly means the type should not exist — unify
instead (invariant I10).

Seeded from the post-Phase-D codebase; updated 2026-07-28 after Phase G and
for the v3 plan. Rows marked ⚠ were problems Phase G fixed and are kept as a
record of what not to do again.

## Pipeline stages

`surface` → `resolved` → `checked/core` → `ir` → `closure ir` → `bytecode` →
`runtime`

## Names and identity

| Concept | Stage | Type | Distinguishing invariant |
|---|---|---|---|
| Interned string | all | `solveig_base::Symbol` | u32 index into the Session-owned interner; text is borrowed as `Ref<'_, str>` |
| Name display lookup | all | `Names` | explicitly threaded; **no globals** (G1 deleted the process-global registries) |
| Module-local name display delta | checked | `NameScratch` | type-variable display names allocated during one module check; read-only overlay before being merged into `Names` exactly once after successful checking |
| Module identity | resolved+ | `ModuleId` | index into `ModuleTable`; the table is the sole module-to-`PackageId` mapping |
| Top-level definition | resolved+ | `DefId { module, name }` | globally unique; survives to lowering |
| Local binder | checked | `VarRef::Local(Symbol)` | scoped by the checker's context |
| Type constructor | resolved+ | `TyConId` | index into `TyConTable` |
| Data constructor | resolved+ | `CtorId` | index into `CtorTable` |
| Class | resolved+ | `ClassId` | index into `ClassTable` |
| Instance | resolved+ | `InstanceId` | graph-unique identity stamped before checking; `InstanceDefinition` retains defining, class, and alias-expanded outer-type module ownership so one resolver coherence pass can reject every orphan and overlap before constrained terms are checked |
| Type variable (universal) | resolved+ | `TyVarId` | opaque fresh id allocated by `Names`; display name lives in `Names` side table; lexical resolver scopes decide reuse vs shadowing |
| Type variable (existential) | checked | `EvarId` | solver metavariable; distinct type from `TyVarId` |
| Evidence variable | checked | `EvVarId` | dictionary parameter identity |
| Kind metavariable | checked | `KindMetaId` | kind inference only |
| Kind unifier variable | checked | `KindVar` | private dense ena `UnifyKey`; `KindUnifier` maps sparse public `KindMetaId`s to these keys so seeded ids do not allocate sparse tables |
| Builtin | checked+ | `BuiltinId` | index into the builtin registry |
| String literal | checked+ | `StrLitId` → constant-pool `u32` | per-program pool, not the identifier interner |
| Whole-number literal | surface → checked | `Literal::Int(i64)` / `Literal::BigInt(String)` | values fitting signed 64-bit stay immediate; larger exact decimal values retain owned digits until program-pool construction, never round through Float or host arithmetic |
| Numeric literal default | checked | `NumericDefault` (internal) | pending whole-literal preference attached only to a numeric-constrained `EvarId`; resolves through evar chains to the closed Int/BigInt/Float defaulting rule before generalization |
| Checked pattern result | checked | `PatternCheckResult` (internal alias) | one pattern-checking step returns its updated ordered context, context-specialized pattern, and newly bound variables together; the specialized pattern is also the sole input to exhaustiveness checking |

## Source positions and diagnostics

| Concept | Stage | Type | Distinguishing invariant |
|---|---|---|---|
| File | all | `FileId` | index into `SourceMap` |
| Byte range in one file | all | `Span` | `{ start: u32, end: u32 }`, Copy; converts to/from `text_size::TextRange` while the public API migrates incrementally |
| Range with file | all | `FileSpan` | `Span` + `FileId` |
| Source position | source + lsp | `SourcePosition` | zero-based line/character pair; character units are meaningful only with an explicit `PositionEncoding` |
| Position encoding | source + lsp | `PositionEncoding` | negotiated editor/LSP code-unit choice; currently `Utf8 \| Utf16`, with UTF-16 as the default |
| LSP position | lsp | `lsp_types::Position` (H12) | protocol DTO only; converted to/from `SourcePosition` at the LSP boundary |
| Diagnostic | all | `solveig_base::Diagnostic` | the only user-facing error/warning type |
| LSP diagnostic | lsp | `lsp_types::Diagnostic` (H12) | protocol DTO only; generated from `solveig_base::Diagnostic` during `publishDiagnostics` |
| Semantic hover | ide | `solveig_ide::HoverInfo` | editor-owned hover payload derived from a driver snapshot: file byte span, Solveig signature/type/module heading, optional doc text, optional definition provenance, and optional Markdown before protocol formatting |
| LSP hover | lsp | `lsp_types::Hover` (H13) | protocol DTO only; generated from `HoverInfo` as Markdown at the LSP boundary |
| Source symbol kind | ide | `solveig_ide::SourceSymbolKind` (H14/R8) | editor-owned declaration category derived from a driver snapshot; does not encode LSP enum values |
| Source symbol | ide | `solveig_ide::SourceSymbol` (H14/R8) | editor-owned source declaration tree with full span, selection span, optional container, and nested constructor/method children |
| Semantic token kind | ide | `solveig_ide::SourceSemanticTokenKind` (H15/R8) | editor-owned coloring category derived from CST plus retained semantic facts; includes Solveig method/operator distinctions before LSP encoding |
| Semantic token modifier | ide | `solveig_ide::SourceSemanticTokenModifier` (H15/R8) | editor-owned declaration/definition/readonly/default-library marker; independent of LSP bit positions |
| Semantic token modifier set | ide | `solveig_ide::SourceSemanticTokenModifiers` (H15/R8) | compact set over `SourceSemanticTokenModifier` with stable iteration order for protocol conversion |
| Semantic token | ide | `solveig_ide::SourceSemanticToken` (H15/R8) | editor-owned classified `FileSpan`; never stores protocol-relative deltas or LSP legend indexes |
| Source text edit | ide | `solveig_ide::SourceTextEdit` (H16/R8) | editor-owned edit over one `FileId` + byte `Span` + replacement text; does not store URIs, document versions, or LSP ranges |
| Source code action | ide | `solveig_ide::SourceCodeAction` (H16/R8) | editor-owned quick-fix payload with a trigger `FileSpan` and source edits; produced from structured driver snapshot facts before LSP conversion |
| Typed-hole fact | checked + ide | `solveig_check::inference::holes::HoleInfo` (H16/#169) | zonked expected type, lexical typed bindings, and the exact unqualified constructor IDs that source may name at the hole; aggregate checker constructor knowledge is deliberately excluded from insertion visibility |
| Source completion item kind | ide | `solveig_ide::SourceCompletionItemKind` (H17/R8) | editor-owned completion category before LSP icon mapping; covers variables, functions, constructors, types, classes, methods, modules, and keywords |
| Source completion item | ide | `solveig_ide::SourceCompletionItem` (H17/R8) | editor-owned completion payload with label, kind, optional detail, and optional documentation; no protocol DTOs or client filtering state |
| Source completion candidate | ide | `solveig_ide::source_completion::SourceCompletionCandidate` (H17/R8/#169 internal) | retained expression-scope candidate plus optional source file, visibility span, and qualifier; the cursor at a typed prefix's body-end boundary remains visible before producing `SourceCompletionItem`s |
| Source completion context | ide | `solveig_ide::completion::CompletionContext` (#169 internal) | ephemeral CST-backed distinction between ordinary qualified/unqualified scope and one exact import/export/private/re-export selection; stores no protocol state and performs no second parse |
| Source inlay hint kind | ide | `solveig_ide::SourceInlayHintKind` (H18/R8) | editor-owned inlay hint kind before LSP mapping; currently type hints only |
| Source inlay hint category | ide | `solveig_ide::SourceInlayHintCategory` (H18/R8) | settings-facing category for let-binding types, top-level function-parameter types, lambda-parameter types, and inferred signatures |
| Source inlay hint config | ide | `solveig_ide::SourceInlayHintConfig` (H18/R8) | editor-owned category toggles used before protocol conversion; default enables all H18 categories |
| Source inlay hint | ide | `solveig_ide::SourceInlayHint` (H18/R8) | editor-owned inlay hint payload with zero-width `FileSpan`, label, kind, and category; no URI/range protocol state |
| Source document highlight kind | ide | `solveig_ide::SourceDocumentHighlightKind` (H19/R8) | editor-owned read/write highlight category before LSP enum mapping |
| Source document highlight | ide | `solveig_ide::SourceDocumentHighlight` (H19/R8) | document-scoped semantic highlight payload with `FileSpan` and highlight kind; no URI/protocol state |
| Source folding range kind | ide | `solveig_ide::SourceFoldingRangeKind` (H19/R8) | editor-owned fold category for syntax regions versus comment folds before LSP enum mapping |
| Source folding range | ide | `solveig_ide::SourceFoldingRange` (H19/R8) | CST-backed foldable source span for one file; does not encode LSP line-only folding rules |
| Source selection range | ide | `solveig_ide::SourceSelectionRange` (H19/R8) | CST-backed expand-selection chain of nested `FileSpan`s; protocol recursion is added only in the LSP crate |
| Source signature information | ide | `solveig_ide::SourceSignatureInformation` (H19/R8) | editor-owned callable signature label, parameter labels, and optional documentation before LSP conversion |
| Source signature help | ide | `solveig_ide::SourceSignatureHelp` (H19/R8) | editor-owned signature-help payload with active signature/parameter indexes; no protocol trigger context |
| Source document link | ide | `solveig_ide::SourceDocumentLink` (H19/R8) | editor-owned link from an import module-name span to a target path plus optional tooltip; no URI/protocol data |
| Position definition target | ide | `solveig_ide::position::DefTarget` (R9 internal) | exact source span plus `DefId` selected by the one CST-backed position path; used for both declaration and reference positions |
| Position module target | ide | `solveig_ide::position::ModuleTarget` (R9 internal) | exact import module-name span plus `ModuleId`; never stores URI/protocol data |
| Position literal target | ide | `solveig_ide::position::LiteralTarget` (R9 internal) | closed classification for literal tokens whose hover is intrinsic or maps to a builtin constructor such as `Nil` |
| Position target kind | ide | `solveig_ide::position::TargetKind` (R9 internal) | editor-owned classification of one CST token after retained-artifact lookup: definition/reference/local/module/literal/name/keyword/punctuation/trivia |
| Position target | ide | `solveig_ide::position::PositionTarget` (R9 internal) | the single answer for file+offset lookup: CST token, parent node, nearest AST-bearing `CstId`, source spans, and `TargetKind` |
| Signature call site | ide | `solveig_ide::position::SignatureCallSite` (R9 internal) | per-source-application signature-help entry keyed by CST node; stores source span, displayed signature, and argument spans so requests do not scan checked trees |
| Position fact context | ide | `solveig_ide::position::PositionFactContext<'a>` (R9 internal) | borrowed snapshot/docs/constructor/signature-printing tables used only while building per-file position indexes; not retained past artifact construction |
| Position index | ide | `solveig_ide::position::PositionIndex` (R9 internal) | per-file snapshot index from CST tokens and retained IDE facts; `target_at` is the only positional IDE entry point and features walk CST parents from that target |
| LSP location | lsp | `lsp_types::Location` (H14) | protocol DTO only; generated from `FileSpan` for definition/reference responses |
| LSP document symbol | lsp | `lsp_types::DocumentSymbol` (H14) | protocol DTO only; generated recursively from `solveig_ide::SourceSymbol` for hierarchical document symbols |
| LSP workspace symbol | lsp | `lsp_types::SymbolInformation` (H14) | protocol DTO only; flattened from `solveig_ide::SourceSymbol` for workspace-wide search |
| LSP semantic token | lsp | `lsp_types::SemanticToken` / `SemanticTokens` (H15/R10) | protocol DTOs only; generated from `solveig_ide::SourceSemanticToken` at the LSP boundary with relative full-document encoding; R10 removed result-id caching until real per-URI deltas exist |
| LSP code action | lsp | `lsp_types::CodeAction` / `WorkspaceEdit` / `TextEdit` (H16) | protocol DTOs only; generated from `solveig_ide::SourceCodeAction` at the LSP boundary with URI/range conversion |
| LSP completion item | lsp | `lsp_types::CompletionItem` / `CompletionResponse` (H17) | protocol DTOs only; generated from `solveig_ide::SourceCompletionItem` at the LSP boundary with LSP kind and Markdown documentation conversion |
| LSP inlay hint | lsp | `lsp_types::InlayHint` / `InlayHintOptions` (H18) | protocol DTOs only; generated from `solveig_ide::SourceInlayHint` at the LSP boundary with source-map position conversion |
| LSP remaining editor protocol DTOs | lsp | `DocumentHighlight` / `FoldingRange` / `SelectionRange` / `SignatureHelp` / `PrepareRenameResponse` / `DocumentLink` (H19) | protocol DTOs only; generated from H19 `solveig_ide` payloads at the LSP boundary with source-map range and URI conversion |
| Diagnostic label | all | `Label` | primary/secondary flag |
| Typed error detail | check | `TypeError` | converts *into* `Diagnostic`; never rendered directly |
| Resolve error detail | resolve | `ResolveError` | converts into `Diagnostic` |
| Kind error detail | check | `KindError` | shared kind-inference error detail owned by `kind_unify`; converts into `Diagnostic` |
| Check result | driver | `CheckResult` | retained diagnostics/modules/source-map snapshot plus check/reuse module telemetry; compilation failures set `success = false` |
| Cancellable check status | driver | `CheckStatus<T>` (HARDEN-006) | closed completed result versus cooperative cancellation at a safe frontend boundary; cancellation installs no partial `CheckResult`, snapshot, or package cache |
| Compilation snapshot | driver | `CompilationSnapshot` (R8) | retained compiler/project facts from the last check; contains no editor DTOs and is the only source `solveig-ide` reads to derive hover/navigation/completion/etc |
| Project snapshot view | ide | `solveig_ide::ProjectSnapshotView<'a>` (R10) | short-lived borrowed editor-query view over one retained driver snapshot; cannot trigger checking and owns no LSP protocol DTOs |
| Module resolve errors | driver | `ModuleResolveErrors` (R8) | structured resolve errors grouped by module for snapshot-derived IDE quick fixes; user-facing reporting still goes through `Diagnostic` |
| IDE artifacts | ide | `solveig_ide::CompilationArtifacts` (R8 internal) | derived, protocol-agnostic editor indexes built from a `CompilationSnapshot`, including retained typed aliases and module package kinds used for source-faithful hovers and default-library classification; never a source of compiler truth |
| IDE snapshot cache | ide | `solveig_ide::IdeSnapshotCache` (R8 internal) | thread-local memoization of derived editor indexes keyed by snapshot fingerprint; invalidated by source-root/module source hashes and snapshot diagnostic counts |
| Driver error | driver | `DriverError` | infrastructure failures only, not compilation failures |
| Runtime error | vm | `RuntimeError` | scheduler/public failure with a stable message; P4's private defect tag distinguishes catchable language defects from infrastructure failures during execution, while code 5 denotes rejected structural bytecode or an erased runtime value-shape mismatch |
| Source provider | driver | `SourceProvider` | per-`Compilation` source reader; editor overlays shadow disk and can satisfy paths with no backing file |
| Package check cache | driver | `PackageCache` | the sole per-`Compilation` checked-artifact cache for local, implicit, and dependency packages; reuse requires current package/module identity, source hashes, verification mode, and dependency closure, while retained instance-contributor membership makes any changed instance dependency invalidate the whole graph |
| Cached package membership | driver | `CachedPackage` | one package's module ids and source hashes; shared compiler artifacts remain keyed by their blessed module identities |
| LSP server backend | lsp | `solveig_lsp::LspServer` | one async-lsp backend owning the client socket, lightweight protocol state, monotonic revision counter, and single-permit off-thread compiler lane for debounced checks |
| LSP server state | lsp | `solveig_lsp::workspace::ServerState` | one protocol-adapter state map per server; owns negotiated position encoding, workspace roots, document inputs, per-root diagnostic URI sets, completed read snapshots, and the pending async task, but no mutable compiler state |
| LSP workspace input | lsp | `solveig_lsp::workspace::WorkspaceInput` (HARDEN-006 internal) | latest open-buffer text and first-file identity for one root; cloneable into a bounded check plan without sharing a `Compilation` with the protocol loop |
| LSP compiler lane | lsp | `solveig_lsp::workspace::CompilerState` (HARDEN-006 internal) | sole map of mutable per-root compiler workspaces, entered only after the server's one check permit and only on a blocking worker thread |
| LSP workspace check unit | lsp | `solveig_lsp::workspace::Workspace` (HARDEN-008) | compiler-lane-owned `Compilation` for one workspace or single-file root; synchronizes the latest owned overlay set, rebuilds after a caught compiler panic, and periodically rebuilds after exceeding 32,768 interned symbols so identifiers from superseded edits do not accumulate without bound |
| LSP workspace snapshot | lsp | `solveig_lsp::workspace::WorkspaceSnapshot` (R10) | owned clone of a completed check's session/source map/source provider plus shared retained driver snapshot; request futures read this after releasing server/workspace locks |
| LSP workspace check plan | lsp | `solveig_lsp::workspace::WorkspaceCheckPlan` (R10/HARDEN-006) | owned root, first-file identity, and latest open-buffer map captured only after debounce and permit acquisition; at most the active and latest pending revisions are retained |
| LSP workspace check outcome | lsp | `solveig_lsp::workspace::WorkspaceCheckOutcome` (R10) | one completed workspace check result: diagnostics to publish, optional new snapshot, and whether previous diagnostics must be kept because the check failed dishonestly |
| LSP panic marker | lsp | `solveig_lsp::workspace::LspFailure` (R10 internal) | private result from the single LSP panic boundary; marks panics for logging/poisoning without fabricating user diagnostics |

## Syntax and types

| Concept | Stage | Type | Distinguishing invariant |
|---|---|---|---|
| Surface AST origin metadata | surface | `Spanned<T>` | `(node, Span, CstId)` carrier for owned AST nodes; unwrapped surface structs carry an explicit `cst_id` field instead of becoming CST views |
| Import declaration | surface | `ImportDecl` | retains the source module, optional exact alias span, shared `ModuleSelection`, whole directive span, and originating `CstId`; bare imports lower to an empty exact selection rather than an implicit open import |
| Module entity selection | surface | `ModuleSelection` / `ModuleEntity` / `EntityExposure` | explicit all-or-precise selection over spanned names, opaque-or-open-constructor exposure, optional local renames, and the originating `CstId`; shared by the final V1 directive/import surface and IDE position facts |
| Module visibility directives | surface | `ModuleDirectives` / `VisibilityDecl` / `ReexportDecl` | centralized external exports, defining-module privacy, and explicit source-module re-exports retain every directive and its source identity so duplicates remain diagnosable |
| Effective import | resolver | `EffectiveImport` | one explicit or implicit dependency with its selection, qualifier policy, canonical module name, and exact source span; implicit Prelude imports open published names but reserve no short qualifier |
| Imported API view | resolver | `Imported<T>` | pairs the complete visible API used by qualification with the exact projected API used by unqualified lookup, preserving stable definition identity across selection and rename |
| Expression | surface | `SurfaceExpr` | has sugar (`do`, `OpSeq`, operator sections), unresolved names; backticked value infix reuses the operator/fixity payload |
| Expression | checked/core | `TermExpr<A, P>` | resolved names, evidence nodes, type annotations |
| Pattern | surface | `SurfacePattern` | unresolved constructor names |
| Pattern | checked/core | `Pattern<A>` | `CtorId`-resolved, annotated |
| Multi-pattern match arm | checked/core | `MatchArm<A, P>` | one checked arm for a top-level equation group; its pattern vector is arity-aligned with `TermExpr::Match` scrutinees before lowering |
| Pattern | ir / closure ir / bytecode | `LowerPattern` | lowered runtime-pattern shape with constructor tags and literals; shared below core because invariants do not change |
| Case arm | ir / closure ir | `LowerCaseArm<E>` | shared lowered pattern + stage-specific expression body; bytecode keeps `MatchArm` for jump targets and bind slots |
| Type | surface | `SurfaceTy` | unresolved names |
| Type alias declaration | surface | `SurfaceDefinition::TypeAliasDef` | unresolved top-level alias syntax; becomes a resolved `TypeAlias` during name resolution and never reaches the checker as syntax |
| Type | checked/core | `Ty` | `TyConId`/`TyVarId`-resolved |
| Low-level I/O failure | Prelude/runtime boundary | `IOError` / `IOErrorKind` (#170) | one stable cross-platform cause, primitive operation, and diagnostic platform message; `Task a` fixes this error type while domain APIs retain their own richer errors |
| Thread identity type | checked/runtime boundary | primitive `ThreadId` / `Value::ThreadId(u64)` (I7/HARDEN-004) | opaque at the language level; the runtime payload is a monotonic runtime-local `ProcessId`, independent of reusable process storage and with no integer operations |
| Kind | checked | `Kind` | `Star \| Arrow \| Meta` |
| Kind unifier | checked | `KindUnifier` | the only kind unification engine; wraps ena's in-place union-find and owns kind meta creation, unification, resolution, and defaulting |
| Kind unifier root value | checked | `KindValue` | private ena root value for kind metas; records whether a union-find root is still unknown or solved to a kind |
| Type scheme | checked | `Scheme` | the only place quantifiers and predicates live |
| Type-check environment | checked | `TypeCheckEnv` (#169) | owning aggregate of dependency and local resolved type APIs built by the driver before a module check; separately retains exact unqualified constructor IDs for sound source hole fills, excludes `Names`, and is borrowed by checking |
| Type-check table view | checked | `ModuleTables<'a>` (#169) | short-lived borrowed view of immutable checking tables, including the distinct hole-visible constructor slice; a checker cannot mutate or clone these APIs while processing a module |
| Application inference spans | checked | `AppInferenceSpans` | checker-internal carrier for one application inference step; keeps the full application span for retained typed hover separate from the function and argument spans used by diagnostics |
| Type-check delta | checked | `CheckDelta` | the only mutable module-checking state: function schemes published by earlier groups plus module-local name scratch |
| Class constraint | checked | `Predicate` | single-parameter (decision 2) |
| Evidence | checked | `Ev` | `Var \| Placeholder \| Inst \| Super`; placeholders gone after zonk |
| Fixity | surface | `Fixity` | assoc + precedence, exported via ModuleApi |

## Lowered representations

| Concept | Stage | Type | Distinguishing invariant |
|---|---|---|---|
| Expression | ir | `IRExpr` | de Bruijn indices, dictionaries desugared, **not** closure-converted; `Located(FileSpan, ...)` carries checked source identity through later transformations |
| Multi-pattern lowering row | lower | `LowerMatchRow<A, P>` | private lowering work item for a checked `TermExpr::Match`; stores remaining column patterns plus row-local irrefutable bindings until the decision tree reaches the row body |
| Multi-pattern lowering binding | lower | `LowerMatchBinding` | private lowering link from a source pattern variable to the currently bound match column it should alias |
| Multi-pattern lowering head | lower | `LowerMatchHead` | private lowering discriminator for one explicit constructor or literal column head while compiling `TermExpr::Match` to `IRExpr::Case` |
| Primitive instance forwarder | lower | `PrimitiveForwarder` (O2 internal) | exact builtin id and saturated arity recovered from an instance method that only forwards its parameters to one builtin; permits concrete evidence applications to emit primitive IR without name matching |
| Constrained function plan | lower | `ConstrainedFunction` (O3 internal) | predicate arity plus checked-core body size used only to admit bounded concrete-evidence specialization |
| Function specialization key | lower | `FunctionSpecialization` (O3 internal) | one function `DefId` plus its runtime evidence trees with erased type arguments; uniquely identifies a reusable specialized global without string identity |
| Expression | closure ir | `CCExpr` | closure-converted with explicit captures and known calls; `Located(FileSpan, ...)` preserves the enclosing IR source location for bytecode emission |
| Function | closure ir | `CCFunction` | capture list + arity |
| Program | ir / closure ir | `IRProgram` / `CCProgram` | pre/post closure conversion; carries exact decimal BigInt constants separately from text constants |
| Instruction | bytecode | `Instr` | `repr(u8)`, Copy, at most 16 bytes; flat with resolved jumps; O5 profile-selected local/int binary and known-call superinstructions coexist with the general stack forms, while runtime-only `LoadGlobalCached` replaces a proven evaluated `LoadGlobal` site |
| Chunk | bytecode | `Chunk` in `BytecodeProgram` | one per function/global thunk; its always-built `source_spans` table has exactly one optional `FileSpan` entry per instruction offset |
| Raw bytecode program | bytecode / embedding boundary | `BytecodeProgram` (#178) | public inspectable and constructible compiler data, never an execution capability; `verify` checks every structural invariant and every `Machine::exec_compiled*` path verifies again before runtime construction |
| Verified bytecode capability | bytecode / runtime boundary | `VerifiedBytecodeProgram` (#178 internal) | constructible only by consuming a successfully verified raw program; immutable inside `Runtime`, whose private constructors require this type |
| Bytecode verification failure | bytecode / embedding boundary | `BytecodeError` / `BytecodeErrorKind` (#178) | stable structural category plus optional chunk/instruction location; public execution converts it to controlled `RuntimeError` code 5 rather than dispatching malformed data |

## Syntax trees (v3, Phase H part 1)

| Concept | Stage | Type | Distinguishing invariant |
|---|---|---|---|
| Token kind | lexing | `Token` | significant syntax, trivia, EOF, and virtual layout token kinds; identifiers and custom operators are span-only and never carry interned symbols |
| Positioned token | lexing | `PosToken` | byte span plus line/column; synthetic layout tokens are zero-width and excluded from text reconstruction |
| Parse event | parsing | `Event` | flat `StartNode`/`Token(index)`/`FinishNode`/`Error` stream over the full H1 token stream; H3 consumes it into the CST |
| Token reference | CST | `TokenId` | opaque index into a `SyntaxTree` token stream; separate from parser event `usize` indices |
| Syntax child | CST | `NodeOrToken` | ordered CST child edge to either an arena node or a token stream entry |
| Syntax tree | CST | `SyntaxTree` | owns one file's `la_arena` CST node arena, token stream, root id, token parent table, and explicit comment attachments |
| Syntax node | CST | `SyntaxNode` | arena node with `SyntaxKind`, span, parent id, ordered children, and attached parse diagnostics |
| Node kind | parsing + CST | `SyntaxKind` | hand-written parser/CST node vocabulary; no code generation |
| CST reference | CST + AST + LSP | `CstId` | opaque typed index into a `SyntaxTree` node arena; carried by every AST node after H4 |
| Type alias | resolved | `TypeAlias` | resolved params/body keyed by `DefId`; exported through typed module APIs, fully applied only, and substituted away before the checker sees a `Ty` |
| Doc comment | surface + APIs | `DocComment` | text payload lowered from nearby CST trivia and exported through `DefId`-keyed module API doc maps |

## Runtime

| Concept | Stage | Type | Distinguishing invariant |
|---|---|---|---|
| Value | runtime | `Value` | Copy, at most 16 bytes; immediates + `ObjId` |
| Heap object | runtime | `HeapObject` | Copy, uniform slot; `Forwarded(ObjId)` is observable only inside minor collection; string/byte/payload data and the mutable `Chan` queue live in side stores whose logical bytes are charged exactly once through the owning object |
| Heap reference | runtime | `ObjId` | opaque u32 slot in heap-owned nursery/old ranges; the collector rewrites young ids on promotion, so it is not stable identity |
| Big integer payload | runtime | `BigIntRef` / `BigIntStore` | a Copy owner-relative index from `HeapObject::BigInt` into nursery/old `num_bigint::BigInt` side storage; promotion clones once and major collection frees the old entry with its owner |
| Payload span | runtime | `PayloadRef` / `ByteRef` | owner-relative ranges in the owning object's nursery/old `PayloadStore` / `ByteStore` arena; never independent roots |
| Managed allocation failure | runtime | `ManagedAllocationError` (HARDEN-005 internal) | zero-payload signal from fallible heap-side-store reservation; converted immediately to catchable `HeapExhausted` and never stored in VM state |
| Runtime defect kind | runtime | `DefectKind` (P4/HARDEN-004/HARDEN-005 internal) | closed catchable classification transported without a heap reference while pure bytecode unwinds: explicit error, division by zero, fixed-width integer overflow, or managed stack-entry, managed-heap-byte, process-count, or scheduler-storage exhaustion |
| IO action | runtime | `IoAction` | inert; performed only by the IO machine; typed-error/defect/cleanup variants retain handlers, concurrency variants retain child/channel/timer state, nullary clock variants retain no values, and file/socket variants retain VM operands plus optional byte limits only until conversion to owned host requests |
| Environment action | runtime | `EnvironmentAction` (L3 internal) | inert environment operands or a nullary query retained inside `IoAction` until scheduler-thread validation/allocation |
| Filesystem action | runtime | `FilesystemAction` (L3/V3 internal) | inert VM path and atomic-write content operands retained only until the scheduler resolves/copies them at the runtime-local cwd boundary |
| Captured process result | std/runtime boundary | `std.process.ProcessResult` / `ProcessOutput` (L3/V3) | arbitrary stdout/stderr bytes plus an integer exit status; host output crosses the worker boundary as owned Rust data before becoming one immutable language value, and UTF-8 decoding is an explicit Solveig operation |
| OS action preparation outcome | runtime | `EnvironmentOutcome` / `FilesystemOutcome` (L3 internal) | forces immediate value, typed failure, and worker-request preparation to remain distinct before IO sequencing resumes |
| Continuation frame | runtime | `Continuation` | the single suspension mechanism (I1/J2/L3), including bytecode returns, global publication, typed/defect handlers, cleanup, mask restoration, interruption/exit resumption, and outcome restoration; never a second notion |
| GC root enumeration | runtime | `Roots` | one mutable traversal for VM values that survive allocation, used for nursery relocation, old-generation marking, and the debug heap walk |
| Process identity | runtime | `ProcessId(u64)` (I2/HARDEN-004) | runtime-local monotonic identity independent of physical storage; never reused, carries no encoded slot/generation data, and therefore cannot alias a later process |
| Process storage slot | runtime | `ProcessSlot(usize)` (HARDEN-004 internal) | typed index into the runtime-owned process slot vector; reused only after its former process is terminal and removed, never exposed as `ThreadId` |
| Process table | runtime | `ProcessTable` (HARDEN-004 internal) | maps stable `ProcessId` values to reusable optional slots, retains a bounded free list, and accounts table plus per-process execution-vector capacity at spawn admission |
| Green thread | runtime | `Process` (I2/I6/I8/J1/J2/J3/J4/HARDEN-004) | owns instruction position, lazily allocated private stacks, status, the resumable reduction budget, inherited nested interruption-mask depth, one pending interruption, and at most one pending worker, channel, or timer result; owns no heap memory and is dropped promptly after a non-main terminal outcome is handled |
| Walkable bytecode frame | runtime/debug hook | `ProcessFrame` (I9) | immutable view of one suspended frame's chunk, resume PC, and frame base; yielded-process iteration is current-to-oldest-caller and does not fabricate elided tail-call frames |
| Process status | runtime | `ProcStatus` (I2/J2/L3/HARDEN-004) | runnable/running/blocked/finished/failed/interrupted/exited state; a terminal child outcome remains rooted only until the scheduler handles it, while terminal `main` remains rooted through structured sibling shutdown |
| Interruption reason | runtime | `Interruption` (J2) | closed asynchronous cancellation reason kept separate from typed errors, defects, and synchronous program exit; currently only explicit thread kill |
| Program exit status | runtime/driver boundary | `ExitStatus` (L3/#180) | typed synchronous status kept separate from errors, defects, and interruption; every terminal main outcome returns to the host only after structured sibling cleanup |
| Process block reason | runtime | `BlockReason` (I2/J1/J3) | closed reason a process cannot run: worker request, blackholed global, typed channel identity, or monotonic timer deadline |
| Timer deadline | runtime | `Deadline` (J3) | typed monotonic millisecond instant local to one runtime; never a wall-clock timestamp or encoded process identity |
| Timer registration | runtime | `TimerEntry` (J3 internal) | one deadline/process pair ordered by deadline then process identity for deterministic simultaneous wakeups |
| Timer clock | runtime | `TimerClock` (J3/L4 internal) | single authority for timer deadlines and public clock reads: elapsed host monotonic plus host system time in real mode, scheduler-advanced monotonic/system time from the Unix epoch in virtual mode |
| Timer queue | runtime | `TimerQueue` (J3 internal) | scheduler-owned ordered registrations plus exactly one real or virtual clock; contains no VM values or heap references |
| Pseudorandom generator | Prelude/runtime boundary | `StdGen` / `Value::StdGen` (L4) | opaque immutable one-word SplitMix64 state; every pure draw returns the next state explicitly and fixed seeds have stable sequences |
| Fresh-generator seeder | runtime | `RandomSeeder` (L4 internal) | one runtime-local SplitMix stream initialized from the scheduler's system clock; no process-global mutation, heap reference, or cryptographic-strength claim |
| Cryptographic random bytes | std/runtime/host boundary | `std.random.SecureRandomError` / `IoAction::SecureRandomBytes` / `IoRequest::SecureRandomBytes` (V3/#180) | an explicit byte count crosses the finite owned worker pool to the host CSPRNG and returns owned `Bytes`; cancellation may safely abandon the owned host call, and it has no seed, generator state, deterministic mode, or relationship to `StdGen` |
| Deterministic test generator | std | `std.testing.Gen a` (V3) | opaque pure `StdGen -> (a, StdGen)` transition; property runs receive and return explicit generator state and never consult `newStdGen`, host entropy, a registry, or global mutable state |
| Scoped parser bridge | std | `std.parser.parseStream` over existing `Stream scope e [token]` and `StreamInput token` (V3) | demand-drives the one strict stream protocol only while the pure parser awaits; upstream failures stay in `IO e`, grammar rejection stays in `Either (ParseError custom) value`; the current cursor retains all supplied tokens, so incremental pulling is not a bounded-memory claim |
| JSON codec | std | `std.json.Decoder e a` / `Encoder a` (V3) | one public symmetric codec vocabulary: primitive and homogeneous decoders retain direct byte parsers and typed application errors, value decoding supports heterogeneous composition at an explicit bounded-tree boundary, and encoders construct the existing `Json` representation for the existing renderer |
| Exact JSON number | std | `std.json.JsonNumber` (V3/V4) | opaque validated RFC 8259 number spelling; construction checks grammar and the selected number-byte limit before the invariant-bearing value exists |
| JSON resource policy | std | `std.json.JsonLimits` (V3/V4) | opaque immutable positive byte/depth/container limits changed only through named transformations, so positional integers and invalid policies cannot cross the public boundary |
| JSON object codec component | std | `std.json.FieldDecoder e a` / `FieldEncoder a` / `VariantEncoder a` (V3) | heterogeneous required/optional/defaulted fields and projected tagged cases compose without a registry, dynamic type, duplicate object representation, or alternate parser/renderer |
| JSON codec path | std | `std.json.JsonPathElement` (V3) | closed field-name or array-index segment carried through direct/value decoding and nested encode failures; syntax positions remain owned by `std.parser.ParseError` |
| JSON decoder error | std | `std.json.DecodeError e` (V3) | distinguishes existing `JsonError` failures from application validation data of type `e` at a field/index path; mapping never stringifies the application error or erases parser positions, expectations, or commitment |
| Runtime IO request identity | runtime | `RequestId` (I2/I8) | typed reusable slot in the runtime request table; identifies at most one outstanding operation and carries no encoded process data |
| Runtime global index | runtime | `GlobalIndex` (I2) | typed identity used when a process blocks on a blackholed global |
| Global thunk slot | runtime | `GlobalSlot` (I5/O4) | one thunk lifecycle: unevaluated chunk, evaluating owner plus waiter list, evaluated value, or cached failure; O4 mirrors published values into a dense GC-rooted array for patched load sites |
| Global evaluation transition | runtime | `GlobalEval` (I5 internal) | result of entering one global slot: an existing value, a newly entered thunk, or a process parked on another owner |
| Interpreter step outcome | runtime | `StepOutcome` (I2/J2/L3) | the scheduler-facing reason `run` returned: yielded, blocked, finished, failed, interrupted, or exited |
| Interpreter view | runtime | `Interpreter<'a>` (I2 internal) | short-lived split borrow of one active `Process` plus shared `Runtime` fields; owns no state |
| Shared runtime state | runtime | `Runtime` (I2/I8/J1/J2/J3/O4/#178/HARDEN-004) | privately constructed only from `VerifiedBytecodeProgram`; owns that bytecode plus its patchable instruction stream, global lifecycle and evaluated-value caches, heap, immutable post-startup constructor caches, stable-identity process table, run queue, scheduler-owned channel and timer waits, and the cancellable IO subsystem |
| Lightweight-process scheduler | runtime | `vm::scheduler::schedule_io` (I7 internal) | sole FIFO loop that steps runnable IO processes and applies the locked main/non-main completion and failure semantics |
| Runtime IO subsystem | runtime | `IoSubsystem` (I8/J2/J5/L1/U2/V3/#180/HARDEN-008 internal) | owns finite worker senders, shutdown acknowledgements, live-only handle-to-worker routes, readiness sockets, one shared completion receiver, reusable request slots, live child/upload maps, immutable args/cwd, and no VM values or heap references; closed resources retain no per-identity slot |
| Owned host streams | runtime/host boundary | boxed `BufRead + Send` / `Write + Send` in `WorkerHost` (#180 internal) | each embedding stream moves to exactly one dedicated worker, so an uncancellable host call can outlive runtime teardown without retaining caller borrows or introducing shared VM ownership |
| Worker IO request | runtime/host boundary | `IoRequest` / `IoWork` (I8/U2/#180 internal) | owned plain-Rust operation plus typed request id, any runtime-enforced input limit, and an explicit worker-shutdown command; process work additionally carries its cancellation receiver; safe to move off the scheduler thread and contains no VM reference |
| HTTP host request | runtime/host boundary | `HttpRequest` / `HttpRequestBody` (U4/V3 internal) | validated method/URL/header/query data plus a closed empty/bytes/chunks/file/form/pending-stream/attached-reader body state, finite header/deadline/redirect policy, replay permission, and an optional total response quota; fully owned and contains no VM value before host execution |
| HTTP response payload stage | host/runtime boundary | `HttpResponse<B>` (V3) | one status/header shape parameterized by the actual body stage: owned ureq body during acquisition, bounded bytes for strict completion, or HandleId for a scoped response; no VM value crosses a worker boundary |
| Scoped HTTP body | host | `handle::http::HttpBody` (V3) | explicit unbounded-total, bounded-with-remaining-count, or terminal exceeded state in the existing Handle table; every pull remains chunk-bounded, an explicit quota uses one overflow probe, and close drops unread content without draining |
| Live HTTP upload resource | runtime/host boundary | `StreamingHttpUpload` (V3 internal, #163) | scheduler-owned one-slot command sender plus one joined host owner thread; retains no VM value, converts each synchronous reader demand into one ordinary IO completion, and owns the eventual `HttpBody` until scoped close |
| HTTP request configuration | std | `std.http.HttpOptions` (V3, #161/#163) | opaque immutable configuration separates reusable request content and response storage/transfer policy from `Duration`, redirects, and replay permission; it owns no live connection, file, stream, client, or generator |
| HTTP request content | std | `RequestContent` / `RequestBody` (V3 internal, #163) | raw header/query settings plus a closed empty/bytes/text/builder/file/JSON/form source; configuration owns no open resource and rank-2 scoped input is supplied separately |
| HTTP response policy | std | `ResponsePolicy` (V3 internal, #163) | independent header, whole-buffer, optional total-transfer, and per-pull byte bounds; an absent total quota does not disable bounded pulls |
| HTTP host failure | host/runtime boundary | `HttpFailure` (U4/V2/V3 internal) | closed transport/TLS/timeout/redirect/replay/request-file/header-bound/body-bound classification independent of ureq's non-exhaustive error representation; converted to public `IOError` only on the scheduler thread and wrapped by std's `HttpError` |
| Filesystem worker operation | runtime/host boundary | `FilesystemRequest` / `FilesystemFailure` (L3/V3/#180 internal) | resolved owned paths, copied atomic-write bytes, and operation-specific host failures; contains no VM value and runs only on the finite owned blocking pool, where cancellation discards a late result rather than pretending to cancel the host syscall |
| Process worker operation | runtime/host boundary | `ProcessRequest` / `ProcessFailure` (L3/U2/V3 internal) | owned executable, arguments, cwd, resolved environment, typed input policy, per-stream retain policies, and optional per-captured-stream limit plus spawn/pipe failure; contains no VM value and invokes no shell |
| Process input policy | std/runtime boundary | `std.process.ProcessInput` / `process::ProcessInput` (V3 internal) | closed strict-bytes versus live-streamed-stdin choice; prevents a runtime request from carrying contradictory bytes-plus-stream flags |
| Process worker signal | runtime/host boundary | `ProcessSignal` (U2/V3 internal) | closed cancellation-or-pipe-failure notification; lets the worker retaining `Child` terminate and reap it while scoped input/output workers own only pipe handles |
| Scoped child handle | std/runtime boundary | `std.process.ProcessHandle scope` / package-private `std.prim.ChildProcess` / `Value::ChildProcessId` (V3/V4) | opaque rank-2-scoped live-child capability; the language value stores only a monotonic side-table identity, is not a Prelude/application type, and cannot outlive `withProcess` through a well-typed result |
| Child-process identity | runtime | `ChildProcessId(u64)` (V3/HARDEN-008) | monotonic key into one runtime's live-only child map; ids are not reused, encode no process state, and leave no table slot after close |
| Live child resource | runtime/host boundary | `StreamingProcess` (V3 internal) | scheduler-owned command senders plus one join handle for a host manager that solely owns `Child`; contains no VM value and is joined before scoped close completes |
| Live child pipe command | runtime/host boundary | `ReadCommand` / `InputCommand` / `ControlCommand` (V3 internal) | closed request-id-bearing protocol for one bounded read, one acknowledged stdin operation, child wait/termination/close, cancellation, pipe failure, and shutdown |
| Live child pipe failure | runtime/host boundary | `PipeFault` (V3 internal) | cloneable operation, portable error kind, and message copied from a pipe worker so the sole child owner can fail waiters without sharing `io::Error` or VM state |
| Live child endpoints | runtime/host boundary | `ProcessEndpoints` (V3 internal) | one setup result containing only the optional stdin/stdout/stderr command senders selected by the typed process policies |
| IO cancellation target | runtime | `IoCancellation` (V3 internal) | closed strict-worker signal versus live-child identity choice retained per `RequestId`; cancellation cannot accidentally address the wrong subsystem |
| Worker IO completion | host/runtime boundary | `IoResult` / `IoFailure` / `IoCompletion` (I8/J5/U2/V2 internal) | plain Rust text/bytes/socket identities, contextual `io::Error`, or a bounded-read overflow; converted to stable `IOError` causes and heap values only after scheduler wakeup; bounded text and byte reads retain distinct operation identity |
| Worker request ownership | runtime/host boundary | `RequestOwner` (J2/U2 internal) | distinguishes a process-owned request from a cancelled tombstone whose eventual host completion must only free the request slot; child-process tombstoning also sends its worker cancellation signal |
| Worker request slot | runtime | `RequestSlot` (V3/#180/HARDEN-008 internal) | one reusable `RequestId`'s owner, optional worker association, typed cancellation target, opening/closing handle transition, and child/upload resource being joined; cancelled acquisition closes an unclaimed host resource before its live route is removed |
| Host resolution request | runtime/host boundary | `IoAction::ResolveHost` / `IoRequest::ResolveHost` (J6/V3/#180) | heap host string becomes owned Rust text at a safe point; blocking DNS runs on the finite owned pool, may be safely abandoned, and yields distinct resolved IP spellings ordered IPv4 before IPv6 |
| Channel identity | runtime | `ChanId` (J1) | typed wrapper around the current `ObjId` of a validated `Chan`; scheduler roots rewrite it when nursery collection moves the channel |
| Channel | runtime | `Chan` (J1) | first mutable shared heap object; owns a FIFO side-payload queue, optional positive capacity, and closed flag; old-to-young queue writes enter the remembered set |
| Channel waiter queues | runtime | `ChannelWaiters` (J1 internal) | scheduler-owned independent FIFO sender and receiver queues for one `ChanId`; parked sender values are GC roots rather than heap-object fields |
| Pending channel result | runtime | `ChannelResult` (J1 internal) | one scheduler wakeup payload retained by a runnable process: a rooted value or closed notification |
| Channel operation outcome | runtime | `ChannelOutcome` (J1 internal) | ephemeral result of one non-allocating channel transition: ready value, open-empty, closed, or parked |
| Resolved IP address | std.net | `IpAddress` (V3) | opaque canonical system-resolver result; arbitrary text cannot masquerade as an already-resolved address |
| Network endpoint | std.net | `Endpoint` (V3) | one `IpAddress` paired with one validated `Port`; keeps address and port domains distinct from strings and integers |
| Scoped TCP resources | std.net | `TcpConnection scope` / `TcpListener scope` (V3) | rank-2 callback scope prevents a connection, listener, or derived TCP stream from escaping deterministic close |
| Scoped UDP resource | std.net | `UdpSocket scope` (V3) | rank-2 callback scope prevents a bound datagram socket or derived datagram stream from escaping deterministic close |
| Datagram | std.net | `Datagram` (V3) | one complete immutable byte payload paired with its typed source `Endpoint`; message boundaries are never represented as TCP-like EOF chunks |
| TLS trust policy | std.tls | `TlsTrust` (V3) | closed platform-trust or caller-supplied PEM-root choice; neither constructor disables certificate-chain or server-name verification |
| TLS client configuration | std.tls | `TlsOptions` (V3) | opaque immutable trust plus optional verified-name override; owns no connection, ambient mutable client, or insecure mode |
| Scoped TLS connection | std.tls | `TlsConnection scope` (V3) | verified encrypted byte-stream capability over one scoped TCP socket; rank-2 ownership prevents it or a derived TLS stream from escaping cleanup |
| TLS public failure | std.tls | `TlsError` (V3) | closed invalid-chunk, TCP setup, or contextual host TLS failure domain; preserves configuration, protocol, transport, and cancellation classification in `IOError` |
| Socket identity | runtime | `SocketId(u64)` (J5/V3/HARDEN-008) | monotonic key into one runtime's live-only TCP-or-UDP socket map; ids are not reused, so stale values cannot alias later OS resources, and closed identities retain no table slot |
| Socket value | runtime | `Value::SocketId` / package-private `std.prim.Socket` (J5/V3/V4 internal) | package-internal opaque transport identity only; contains no descriptor, is not a Prelude/application type, and is hidden behind scoped std.net/std.tls resource types |
| Socket subsystem input | runtime/host boundary | `SocketSubsystem` / `SocketCommand` / `SocketRequest` (J5/V3 internal) | scheduler-side command sender plus `mio::Waker`; the single event-loop thread owns the poller and every TCP/UDP resource |
| Socket event loop | runtime/host boundary | `SocketLoop` (J5/HARDEN-008 internal) | one scoped thread's poller, command receiver, shared completion sender, monotonic identity counter, and live-only ordered resource map; contains no VM values or heap references |
| Socket side-table entry | runtime/host boundary | `SocketEntry` (J5/V3 internal) | closed TCP-listener, TCP-stream, or UDP-datagram state with FIFO pending operations and dynamic readiness registration; a connected stream optionally owns one client TLS session; contains no VM value or heap reference |
| Client TLS session | runtime/host boundary | `TlsState` (V3 internal) | one uniquely owned, boxed connection-local Rustls session plus FIFO plaintext operation queues and a finite 64-KiB plaintext buffer; preserves the existing socket identity, poller, cancellation route, and completion table |
| TLS host failure | host/runtime boundary | `TlsFailure` (V3 internal) | closed configuration, protocol, or contextual transport classification converted to public `IOError` only on the scheduler thread |
| Pending socket operation | runtime/host boundary | `ConnectRequest` / `ReadRequest` / `WriteRequest` / `DatagramReadRequest` / `DatagramWriteRequest` (J5/V3 internal) | owned request context and bounded buffers retained only by the socket thread until readiness, cancellation, or close; datagram operations preserve one-message boundaries |
| Socket cancellation effect | runtime/host boundary | `CancelEffect` (J5 internal) | closed distinction between request absence, removing one operation while retaining its socket, and cancelling an unreturned connecting socket by closing it |
| Handle identity | runtime | `HandleId(u64)` (L1/HARDEN-008) | monotonic key routed through one runtime's live-only handle-to-worker map; ids are not reused, so stale values cannot alias later resources, and closed identities retain no route or label |
| Handle value | runtime | `Value::HandleId` / compiler-known `Handle` (L1) | opaque identity only; contains no descriptor and GC never closes it |
| Host handle table | runtime/host boundary | `HandleTable` / `HostHandle` / `HostFile` (L1/L2/V3/#180/HARDEN-008 internal) | one owned worker stores only its live standard stream, file, or HTTP response body in an ordered map; close removes paths and all other per-resource metadata, files retain logical position/read-ahead/write buffering while live, and HTTP bodies support bounded binary reads and close without draining |
| Handle mode | runtime/host boundary | `FileMode` / `Buffering` (L1/S4 internal) | closed decoded representation of `std.io.IOMode` and `std.io.BufferMode`; constructor metadata is decoded before host work, never by numeric tags |
| Handle worker operation | runtime/host boundary | `HandleRequest` / `HandleOutput` / `HandleFailure` (L1/L2 internal) | owned text-or-byte operation and operation-specific outcome crossing the worker boundary without any VM value or heap reference |
| Byte string | runtime | `HeapObject::Bytes` / compiler-known `Bytes` (J5, moved from L2 by #95, bulk scans U3.2/V4 internal) | immutable byte-arena payload; distinct from `String`, which is guaranteed UTF-8; package-private bulk span/find operations borrow this same payload and introduce no scanner-side representation |

## Packages (Phase S)

| Concept | Stage | Type | Distinguishing invariant |
|---|---|---|---|
| Package identity | all | `PackageId` | index into the package table; threaded through loaded modules and both module API stages |
| Package | solveig-package | `Package` | name, version, root, kind, sorted source files and dependency ids |
| Package graph | solveig-package | `PackageGraph` | canonical path-dependency DAG with unique package names; root id indexes the package table |
| Package kind | solveig-package | `PackageKind` | `Local \| Implicit \| Dependency`; replaces name-matched prelude checks |
| Manifest | solveig-package | `Manifest` | parsed `solveig.toml`; unknown keys are errors and `[language].implicit` is the data-owned auto-import list |
| Loaded module | resolved/project | `ModuleFile` | parsed source plus the owning `PackageId`; a package-backed module name starts with its package name |
| Module API name projection | resolved | `ApiNames` | one category-preserving term/type/alias/constructor/class name set used for both external and defining-module-private projections; it stores no definition identity or type facts |
| Untyped module API | resolved | `ModuleApi` | complete names and metadata plus separate external, defining-module-private, and re-export provenance projections and the owning `PackageId`; its defining-module view excludes re-export-only bindings while package-relative import views preserve stable `DefId`s through renames |
| Typed module API | resolved+checked | `TypedModuleApi` | checked definition tables plus the same owning package identity; package/import/re-export projections select by stable `DefId`, so renamed names do not duplicate or rewrite type facts |
| Compiler library location | solveig-package | `LibraryLocation` | absolute selected `lib` root plus its discovery origin |
| Compiler library origin | solveig-package | `LibraryOrigin` | `Environment \| Executable \| Embedded`; preserves the locked search order |
| IDE source-edit refusal | solveig-ide | `SourceEditError` | `PackageKind` is the sole authority: dependency and implicit sources stay queryable but cannot receive IDE-generated edits |

## Formatter (Phase T)

| Concept | Stage | Type | Distinguishing invariant |
|---|---|---|---|
| Layout document | solveig-fmt | `pretty::Doc` | from the `pretty` crate; not hand-rolled |

## Things that must never gain a second implementation

- Interning and name lookup (one `Session`/`Names`, no globals).
- Diagnostics (one `Diagnostic`, one sink, one renderer).
- Pattern representation below the core AST (one type).
- Position mapping (one `SourceMap`; LSP conversion at the boundary only).
- The GC root enumeration (one `Roots`).
- The scheduler's notion of "safe point" — one definition, used by preemption,
  interruption delivery, GC, and (later) debugger stepping.
- The syntax tree: one CST, one owned surface AST lowered from it. No second
  parser output, no "v2" node types alongside existing ones.
- **Kind unification** — one `kind_unify` module (task R7). It was written three
  times: `data_kind_infer`, `signature_infer`, `class_kind_infer`.
- **Position resolution** — one path (ARCHITECTURE.md §6). A previous second
  implementation re-lexed the file and built a throwaway `Session` per hover.
- **Predicate entailment and splitting** — one `entail`, one `split`.
- **SCC and topological ordering** — one helper per graph kind, with explicit
  deterministic tie-breaking.
