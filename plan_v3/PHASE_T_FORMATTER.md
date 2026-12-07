# Phase T — `solveig fmt`

Requires Phase R (the CST repair is what makes this safe) and Phase S (so the
formatter can refuse dependency files).

Style: **fourmolu-flavoured with good defaults.** The only configuration is
line width, default 100. Formatter options are a bikeshed and a compatibility
burden; gofmt's austerity is the model.

Library: `pretty` for the layout combinators (Wadler, "A prettier printer",
1998; Lindig, "Strictly Pretty", 2000 for the strict rendering). Do not
hand-roll the fitting logic.

## Architecture

The formatter lives in its own crate, **`solveig-fmt`**, depending on
`solveig-syntax` only. It does not need names, types or the driver — formatting
is a pure function from CST to text. That independence is the point: it makes
the round-trip property testable in isolation and keeps the formatter out of the
compilation pipeline.

```
source ──parse──> CST ──build──> Doc (pretty combinators) ──render(width)──> text
```

## Tasks

### T1 `Doc` construction from the CST
- Walk the CST, emitting `pretty` combinators: `group` for constructs that fit
  on one line or break entirely, `nest` for indentation, `line`/`softline` for
  breakable spacing.
- Trivia comes from the CST's explicit attachment (R4), not from re-derivation.
  A comment attached to a node is emitted with that node; blank-line runs
  collapse to at most one blank line.
- Constructs to handle explicitly, each with a golden: signatures (with
  `forall` and contexts), function definitions, `data` with constructors,
  `class`/`instance` bodies, `let`/`in`, `case` with nested patterns, `do`
  blocks, `if`/`then`/`else`, lambdas, operator chains with mixed fixity,
  application chains, parenthesized expressions, list literals, sections and
  backticked infix, imports, fixity declarations, type aliases.

### T2 Layout-sensitive constructs
`do` blocks and `where`-style class/instance bodies depend on indentation.
Normalize indentation; **preserve statement-per-line structure** (do not
reflow multiple statements onto one line).

### T3 Verification — hard gate
All of these must hold over **every** file in `examples/`,
`tests/golden/run/**`, `lib/prelude/`, `lib/std/`:

- **Round-trip:** `parse(format(src))` equals `parse(src)`, comparing
  normalized ASTs (trivia-free). This is the property that matters: formatting
  must not change the program.
- **Idempotence:** `format(format(src)) == format(src)`.
- **Trivia preservation:** every comment in the input appears exactly once in
  the output.
- **Width respect:** no line exceeds the configured width unless it contains a
  single unbreakable token longer than the limit.

Express round-trip and idempotence as `proptest` properties over generated
programs *in addition to* the fixed corpus — generated input finds the cases
the corpus does not.

**If round-trip cannot be satisfied for `do` blocks within reasonable effort,
STOP and report.** A formatter that occasionally corrupts code is worse than no
formatter. This is an explicit exception to shipping something, and it is the
reason the CST repair came first.

### T4 CLI
`solveig fmt [--check] [--stdin] [paths…]`. `--check` prints a diff and exits
non-zero (for CI). A file with a parse error fails cleanly and is left
untouched — never write a partially formatted file. Refuses non-`Local`
packages (Phase S).

### T5 LSP wiring
`textDocument/formatting` and `textDocument/rangeFormatting` delegating to the
same crate. Range formatting formats the smallest enclosing top-level
definition, not an arbitrary token span — arbitrary ranges cannot be formatted
correctly in a layout-sensitive language, and pretending otherwise produces
corrupt output. `onTypeFormatting` is out of scope.

### T6 VS Code integration
- The extension already routes formatting through the server once
  `documentFormattingProvider` is advertised; verify format-on-save works.
- Add a `Solveig: Format Document` command for explicit invocation, and
  document that `editor.formatOnSave` is the editor's own setting — do not
  reimplement it.
- Document in `docs/formatting.md`: the style, the single option, how to run in
  CI, and the guarantee (`--check` clean implies round-trip safe).

## Exit criteria
- All T3 properties hold over the full corpus, plus proptest generators.
- `solveig fmt --check` usable in CI; parse errors leave files untouched.
- LSP formatting and range formatting work; format-on-save verified in VS Code.
- `docs/formatting.md` written.
