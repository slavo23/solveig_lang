# EDITOR_SUPPORT.md — strategy for editor tooling

Design note behind Phase H. Read before starting H1.

Priority: **VS Code first, Neovim second, everything else at minimal marginal
cost.**

## 1. The layering

| Layer | Mechanism | Cost per editor | Carries |
|---|---|---|---|
| Static grammar | TextMate | one grammar | keywords, literals, comments, operators — coarse, instant, survives parse errors |
| Language server | LSP over stdio | ~5 lines of client config | everything semantic: diagnostics, hover, definition, references, completion, **semantic tokens**, inlay hints, formatting, rename, code actions |
| Structural parser | tree-sitter | one grammar + queries | fast incremental highlighting, structural motions |

The lever that makes "all editors, least effort" true is putting as much as
possible in the **LSP layer**: written once, consumed identically everywhere.
Semantic tokens in particular give Neovim accurate, type-aware highlighting
without anyone writing a Neovim grammar.

## 2. Why keep a TextMate grammar

Because the server is not instant and the file is often unparseable while
typing. A file that is monochrome for a second after opening, or that loses
colour when you delete a bracket, reads as "unfinished language". The static
grammar is the floor; semantic tokens are the ceiling. This is terraform-ls's
documented policy, and it is why H15 advertises `augmentsSyntaxTokens: true`.

Corollary: **do not invest in a sophisticated TextMate grammar.** Regexes
cannot know that `foo` is a local binder rather than a top-level function; the
server can.

## 2b. Framework: `async-lsp`, not `tower-lsp` (v4)

`tower-lsp` is unmaintained (last release 0.20, 2023). More importantly, two of
its documented design properties are the direct cause of bugs found in this
server: notifications are handled asynchronously (out-of-order risk), and the
`LanguageServer` trait takes `&self`, which forces state-changing notifications
through async locks — that is *why* the server wraps everything in
`Arc<Mutex<ServerState>>` and why a long check blocks hover.

`async-lsp` takes `&mut self` for notifications and returns futures for
requests, which is the snapshot architecture expressed in the framework. The
switch happens as part of Phase R task R9, not separately: retrofitting
snapshots onto tower-lsp is more work than switching. Take `lsp-types` from
`async-lsp`'s re-export to avoid version skew, and adopt `tracing` at the same
time — the server currently has no logging at all, which is why diagnosing
editor misbehaviour was slow.

## 3. Why one stdio server with no extensions

Every LSP client can spawn a process and talk stdio. The moment a server needs
editor-specific glue, supporting editor number three stops being a config
snippet and becomes a project. Phase H therefore commits to: `solveig lsp` on
stdio with no required arguments; no custom protocol methods; works with no
`initializationOptions`; works on a single file with no project root;
negotiates `positionEncoding` rather than assuming UTF-16; degrades gracefully
for clients lacking dynamic registration or `codeAction/resolve`.

## 4. Tree-sitter: rejected, with conditions to revisit

Decision 29 excludes it. A second grammar drifts from the real parser every
time syntax changes, and the CST (decision 21) plus semantic tokens cover what
it would provide — including `selectionRange`, which gives expand-selection
from the *real* parser rather than an approximation.

Revisit only if all of these hold: syntax has been stable for several phases;
Neovim users report semantic-token highlighting is insufficient in practice
(usually latency on large files, or tokens vanishing while unparseable); and
someone will maintain the grammar. If built, `grammar.js` must be checked
against the real grammar in CI over every `.sv` in the repository.

## 5. Formatting: why the CST changes the calculus

Three approaches were considered:

- **Pretty-printer from the AST.** Rejected: the AST discards comments, so
  formatting would delete them.
- **AST + trivia side table.** This was the v2 plan. Workable, but comment
  attachment is genuinely ambiguous — given a comment between two definitions,
  is it trailing the first or leading the second? — and every formatter built
  this way accumulates heuristics that are wrong often enough to annoy.
- **Lossless CST (chosen, decision 21).** Trivia has an exact position in the
  token stream, so nothing is lost and "emit it where it was" is always
  available as a fallback. More importantly, **round-trip verification becomes
  a string equality check** rather than a semantic AST comparison, which turns
  the layout-sensitivity risk from an open question into a mechanical test.

Layout algorithm: Wadler-style combinators following Lindig, "Strictly Pretty"
(2000). Style is fourmolu-flavoured with good defaults; the only configuration
is line width. Formatter options are a bikeshed and a compatibility burden.

The remaining risk is that `do` blocks are indentation-sensitive, so output
must re-parse identically. H24.3 makes that a hard gate over every example,
golden project and the prelude, and instructs the executor to **stop and report
rather than ship** if it cannot be met.

## 6. What the existing VS Code extension gets wrong

- It registers its own **completion** and **document symbol** providers built
  on regex scraping of open buffers. Once the server exists these produce
  duplicate, worse results alongside it. Delete them (H20) — not "keep as
  fallback".
- The grammar predates Phase D: no float or char literals, no fixity keywords,
  a hardcoded operator list even though operators are user-definable.
- Packaging hygiene: keep `.vsix` and `.DS_Store` out of git.
- `language-configuration.json` is **good** — brackets, comments, folding
  markers, a `wordPattern` handling holes and qualified names, indentation
  rules. Keep it; it needs only `do` and fixity keywords added.

The snippets in `extension.js` are worth preserving as a
`contributes.snippets` file, so they compose with server completions rather
than competing.

## 7. The development loop (the owner's daily workflow)

Three loops, and only the slowest involves packaging. This must be documented
in the extension README (H20):

- **Server changes** (99% of iteration): set `solveig.server.path` to
  `target/debug/solveig` in workspace settings; `cargo build`; run "Restart
  Server". Sub-second, no packaging.
- **Extension changes**: press F5 for an Extension Development Host with the
  working tree loaded. No packaging.
- **Real install** (rare): `just install` — release build,
  `cargo install --path crates/solveig`, `npx vsce package`,
  `code --install-extension --force`.
