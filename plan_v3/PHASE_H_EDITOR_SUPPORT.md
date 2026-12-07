# Phase H — Editor support: CST foundation, then LSP

The largest remaining phase, in two parts with a gate between them.

**Part 1 (H1–H8)** replaces the parser's output with a lossless CST and adds
the syntax features that later phases need. Behavior-preserving: same
diagnostics, same program output.

**Part 2 (H9–H24)** builds the language server and editor integration on top.

Required reading before starting: `EDITOR_SUPPORT.md` in full; THEORY.md §CST
and §LSP.

---

# Part 1 — Syntax foundation

Gate: invariant I11 (CST text reconstruction equals source, byte for byte, for
every `.sv` in the repository) must hold before Part 2 begins.

## H1 Trivia-aware lexer

**Context**: `crates/solveig-syntax/src/lexer.rs`.

- Comments (line and block) and whitespace become **tokens**, not discarded
  input. Blank-line runs are recorded, because the formatter needs to preserve
  paragraph breaks.
- Layout tokens for `do` blocks (virtual open/close/separator) are emitted as
  **zero-width synthetic tokens**, flagged as synthetic so text reconstruction
  skips them while structure includes them.
- Acceptance: for every `.sv` in the repository, concatenating every token's
  source text reproduces the file byte for byte. This is a test, not a claim.

## H2 Event-emitting parser

**Context**: `crates/solveig-syntax/src/parser/` (already split in G7).

The parsing logic and the error recovery do not change. What changes is the
output: instead of constructing AST values directly, the parser emits a flat
event stream.

- Events: `StartNode(SyntaxKind)`, `Token(index)`, `FinishNode`,
  `Error(diagnostic)`. A builder consumes the stream and produces the tree.
- Error recovery keeps its current behavior but now produces `Error` nodes
  containing the partial text rather than dropping a definition — this is what
  makes completion work mid-edit.
- `SyntaxKind` is a hand-written enum (decision: no `ungrammar` code
  generation — see DECISIONS #49).
- Migrate function by function, keeping the build green; a temporary
  event-stream→old-AST shim is acceptable *within* this task and must be gone
  by the end of it.

## H3 The CST

- Hand-rolled, not `rowan` (decision 21). Shape:
  `SyntaxNode { kind: SyntaxKind, span: Span, children: Vec<NodeOrToken> }`
  with `NodeOrToken = Node(SyntaxNode) | Token(TokenId)`.
- Every byte of the file is covered by exactly one token, synthetic tokens
  excepted.
- Navigation: parent links (via an id-indexed arena, not `Weak`), child
  iteration, `node_at_offset`, `token_at_offset`, and text reconstruction.
- Acceptance: invariant I11 as a test over every `.sv` in the repository,
  including files with deliberate syntax errors from the diagnostic goldens.

## H4 CST → AST lowering

- The surface AST keeps its current shape and stays **owned** (decision 21):
  fixity resolution reshapes `OpSeq` into a tree, so the AST is not a view.
- Every AST node gains a `CstId` pointing at the node it came from. This is
  what lets the LSP walk from a type back to source structure.
- Everything downstream — resolver, checker, lowering, VM — is untouched.
- Acceptance: all golden suites byte-identical. This task is where the whole
  Part 1 either lands cleanly or does not.

## H5 CST goldens

- A `tests/golden/cst/` category: source → a readable CST dump. Seed with the
  cases where structure is subtle: `do` blocks and layout, operator sequences
  before fixity resolution, `case` with nested patterns, class and instance
  bodies, and three error-recovery cases (missing `=`, unclosed paren,
  garbage token mid-definition).
- These lock the tree shape so later refactors cannot silently change it.

## H6 Type aliases

Required by Phase P (bifunctor IO) and generally useful.

- Syntax: `type Name a b = Ty;` — Haskell-style, **fully applied only**
  (partial application of aliases is excluded; it complicates kinds and
  inference for no gain here).
- Expanded at resolve time; the checker never sees an alias. Diagnostics
  should still mention the alias name where it improves the message —
  decide how far to go, record it.
- Errors: arity mismatch, cyclic alias, alias used partially applied.
- Tests: alias in a signature, nested aliases, alias of a constrained type,
  each error case as a diagnostic golden.

## H7 Doc comments

- Haskell-style: `-- |` before a declaration, `-- ^` after. Captured in the
  CST as trivia and attached to the declaration during lowering.
- Exposed via module APIs so hover and completion can show documentation for
  imported names too.
- Tests: doc comment on a definition, a data constructor, a class method;
  retrieval across a module boundary.

## H8 Operator sections and backticks

- Sections: `(+ 1)`, `(1 +)`, `(subtract 1)`. Right sections of `-` need the
  usual care (`(- 1)` is negation, not a section) — follow Haskell 2010 and
  document it.
- Backtick infix: `` x `elem` xs ``, **with declarable fixity**
  (`` infixl 4 `elem` ``), consistent with symbolic operators.
- Both are new CST node kinds and both must be handled by the formatter later.
- Tests: each form in expression and pattern position where applicable; fixity
  interaction between backticked and symbolic operators; `(- 1)` behaves as
  negation.

**Part 1 exit criteria**: I11 holds; all golden suites byte-identical; CST
goldens in place; type aliases, doc comments, sections and backticks work with
their own goldens.

---

# Part 2 — Language server and editor integration

## H9 Virtual file system

- `SourceProvider` abstraction: filesystem by default, overlay for editor
  buffers. `Compilation::set_overlay(path, text)` / `clear_overlay(path)`.
- Overlays participate in module discovery, so an unsaved new module is
  importable.
- Tests: module existing only as an overlay; clearing reverts to disk; overlay
  for a path with no file on disk.

## H10 Positions and encoding negotiation

LSP positions are `(line, character)` with character counted in **UTF-16 code
units** by default; 3.17 allows negotiating `utf-8`, which Neovim prefers.

- `SourceMap::position(file, offset, encoding)` and the inverse, for
  `Utf8 | Utf16`. The server negotiates in `initialize` and every conversion
  goes through one code path carrying the agreed encoding.
- Tests per encoding: ASCII; 2-byte (é); 3-byte (中); a 4-byte character that
  is a **surrogate pair in UTF-16** (🎉); end of line; end of file; empty file;
  no trailing newline; CRLF; round-trip over every offset of a fixture.

## H11 Checking granularity and single-file mode

- Re-check only modules whose text changed plus transitive dependents; the
  prelude cache from G9 already removes the largest fixed cost.
- **Single-file mode**: an editor opening one `.sv` with no project root must
  still get diagnostics. Walk up for a project marker; if absent, treat the
  file as a one-module project.
- Target p95 under ~200 ms for a 2000-line project; measure and record.
- Tests: leaf edit does not invalidate dependencies; root edit does invalidate
  dependents; a broken module still yields diagnostics for the others; a bare
  file with no project checks.

## H12 `solveig-lsp`: lifecycle and diagnostics

- New crate, `tower-lsp`. One `Compilation` per workspace root behind an
  async-friendly lock.
- `initialize` (advertise capabilities honestly; handle clients without dynamic
  registration), `initialized`, `shutdown`, `exit`, `didOpen`, `didChange`
  (full sync), `didSave`, `didClose`, `didChangeWatchedFiles`.
- Publish diagnostics for every file that has them **and** clear them for every
  file that previously had them and no longer does. Failing to clear is the
  most common bug in new servers.
- Debounce (~150 ms); cancel superseded checks; a stale check must not publish.
- Catch panics at the request boundary so a bug degrades one request rather
  than killing the session.
- Tests: in-process harness driving the server with LSP messages; every
  `tests/golden/diag` fixture becomes an assertion of code plus range.

## H13 Hover

- Type of the innermost expression; full scheme for a definition name; type for
  a constructor; class and scheme for a method; path for a module name.
- Markdown, type in a fenced `solveig` block, doc comment (H7) included.
- Tests: local binder, top-level name, operator, constructor, class method,
  inside a `do` block.

## H14 Definition, references, symbols

- `definition` from the resolution side tables; **verify they are populated for
  term, type, constructor and class references**, and populate any that are not.
- `references` — reverse index, project-wide, with declaration toggle.
- `documentSymbol` — hierarchical: constructors nested under their type,
  methods under their class.
- `workspace/symbol` — project-wide search.

## H15 Semantic tokens

The lever that gives every editor accurate highlighting from one
implementation.

- `textDocument/semanticTokens/full` and `full/delta`.
- Types: `namespace`, `type`, `class`, `typeParameter`, `parameter`,
  `variable`, `function`, `enumMember`, `keyword`, `operator`, `string`,
  `number`, `comment`. Modifiers: `declaration`, `definition`, `readonly`,
  `defaultLibrary`.
- **Derive from resolved/typed artifacts, not a second regex pass.** A local
  binder, a top-level function, a constructor and a class method must be
  visually distinct because the compiler knows which is which.
- Advertise `augmentsSyntaxTokens: true` — semantic tokens refine the TextMate
  grammar rather than replacing it.
- Robustness: emit tokens from whatever the recovering parser produced; never
  emit overlapping or out-of-order ranges; get the relative delta encoding
  right and test it.
- Tests: golden token streams (decoded to readable form) covering every token
  type; a mid-edit file that does not parse; delta requests.

## H16 Typed holes and code actions

- `??` holes as diagnostics (Hint/Information) with the expected type in the
  message, context and suggestions as `relatedInformation`.
- Code actions: fill a hole with a suggestion; add a missing instance method
  stub; add a missing import for an unresolved name found elsewhere; **add a
  type signature from the inferred scheme** (high value in an inferred
  language).
- Tests: each action produces an edit that leaves the file checking.

## H17 Completion

- Locals in scope, current-module top-levels, imported exports, constructors,
  class methods, keywords. Qualified completion after `Module.`.
- `detail` carries the type; `documentation` carries the doc comment;
  `resolve` for expensive fields.
- Offer everything relevant and let the client filter; no fuzzy scoring, no
  type-aware ranking.
- Tests: parameters visible inside a body; `prelude.` lists exports; inside a
  `do` block; at a point where the file does not parse.

## H18 Inlay hints

- Types on unannotated top-level function parameters, `let` bindings, and
  lambda parameters; inferred full signatures for definitions without a
  signature.
- Each category behind a setting. **Instance-selection hints are out of scope
  for now** (owner decision).

## H19 Remaining protocol features

`documentHighlight`, `foldingRange` (definitions, `do`/`case`/class bodies,
comment regions), `selectionRange` (expand-selection by CST node — cheap now
that the CST exists), `signatureHelp`, `rename` with `prepareRename`,
`documentLink` for module names.

## H20 VS Code extension rewrite

**Context**: `solveig_vscode/extension.js` registers its own regex-based
completion and document-symbol providers. Once the server exists these produce
duplicate, worse results alongside it.

- Rewrite around `vscode-languageclient`. **Delete
  `SolveigCompletionProvider` and `SolveigDocumentSymbolProvider` and their
  regex scraping.** Keep the snippets as a `contributes.snippets` file so they
  compose with server completions instead of competing.
- Server discovery: `solveig.server.path` setting → `solveig` on `PATH` →
  clear error with instructions. Launch `solveig lsp` over stdio.
- Commands: restart server, show output/trace channel, show type at cursor.
  Status bar item for server state. Problem matcher so compiler errors land in
  the Problems panel.
- No default keybindings.
- Packaging hygiene: add `.vscodeignore`; ensure no `.vsix` or `.DS_Store` is
  committed. Publish to the Marketplace **and OpenVSX**.
- **Development loop, documented in the extension README** — this is the
  owner's daily workflow and must be written down:
  - server changes: set `solveig.server.path` to `target/debug/solveig` in
    workspace settings, `cargo build`, run "Restart Server". No packaging.
  - extension changes: F5 launches an Extension Development Host.
  - full install: a `just install` target doing release build,
    `cargo install --path crates/solveig`, `npx vsce package`,
    `code --install-extension --force`.

## H21 TextMate grammar refresh

**Context**: the grammar predates Phase D — no float or char literals, no
fixity keywords, hardcoded operator list.

- Add float and char literals with escapes, fixity keywords, a general
  symbolic-operator pattern, `\u{…}` escapes, backticked infix, sections.
- Keep it **deliberately shallow**: it is the fallback layer; H15 provides
  accuracy. Do not attempt scoping or type-vs-term distinctions in regexes.
- Update `language-configuration.json` for `do` and fixity keywords; the rest
  of that file is in good shape and should be left alone.

## H22 Neovim and other editors

- `docs/editors.md` with snippets for Neovim (`lspconfig`, root markers,
  `positionEncoding = "utf-8"`), Helix, Emacs (eglot), Sublime LSP, Zed, Kate.
- **Warn prominently that `.sv` collides with SystemVerilog** in Neovim's
  default filetype detection, and give the `ftdetect` fix.
- Verify Neovim end to end by hand: diagnostics, hover, definition, semantic
  tokens.
- Once stable, upstream a definition to `nvim-lspconfig`.

## H23 Conformance and robustness harness

- A realistic session test: open, many edits including unparseable
  intermediate states, hover/definition/completion at each step, save, close.
  Assert no panic, no stale diagnostics, and no unbounded memory growth across
  1000 edits (meaningful now that G4 removed the interner leak).
- A fuzz-ish test applying random edits, asserting the server always responds.
- `docs/lsp.md`: capabilities, diagnostic mapping, encoding negotiation, and
  what is deliberately unsupported.

## H24 Formatting — `solveig fmt`

Last in the phase: the LSP features have higher daily value, and the CST makes
this dramatically easier than it would have been.

- **H24.1 Layout algorithm.** Wadler-style pretty-printing (`group`/`nest`/
  `line`), following Lindig, "Strictly Pretty" (2000), over a document IR built
  from the CST. Style is **fourmolu-flavoured with good defaults**; the only
  configuration is line width (default 100).
- **H24.2 `do` normalization.** Indentation is normalized, statement-per-line
  structure preserved. Because layout is significant, output must re-parse
  identically.
- **H24.3 Verification.** Hard acceptance criteria over every file in
  `examples/`, `tests/golden/run/**` and the prelude:
  - round-trip: `parse(format(src))` equals `parse(src)` (normalized AST
    comparison);
  - idempotence: `format(format(src)) == format(src)`;
  - trivia: every comment appears exactly once.
- **H24.4 CLI**: `solveig fmt [--check] [--stdin] [paths…]`; `--check` exits
  non-zero on a diff. A file with a parse error fails cleanly and is left
  untouched.
- **H24.5 LSP wiring**: `textDocument/formatting` and `rangeFormatting`
  delegating to the same code. No `onTypeFormatting`.
- If H24.3 cannot be satisfied for `do` blocks within reasonable effort,
  **stop and report**. A formatter that occasionally corrupts code is worse
  than no formatter. This is an explicit exception to shipping something.

## Part 2 exit criteria

- All listed LSP features work, verified by the in-process harness.
- Position mapping passes both encodings' full battery.
- `solveig fmt` passes round-trip, idempotence and trivia tests — or was
  stopped and reported per H24.
- VS Code extension uses the server, ships no regex providers, documents the
  three-loop dev workflow; published to Marketplace and OpenVSX.
- Neovim verified by hand; `docs/editors.md` covers the listed editors.
- All prior suites green.
