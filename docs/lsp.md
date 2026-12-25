# Solveig language server

The `solveig lsp` command provides editor intelligence over the Language Server
Protocol. The bundled VS Code extension starts it automatically for `.sv`
files.

## Install the VS Code extension

First install the `solveig` executable as described in the
[README](../README.md). Then build the extension from the repository:

```sh
cd solveig_vscode
npm install
npx vsce package --out solveig.vsix
code --install-extension solveig.vsix --force
```

If VS Code cannot find `solveig` on its inherited `PATH`, set
`solveig.server.path` to the executable's absolute path. Use **Solveig: Restart
Server** after changing that setting.

## Editor features

The current server provides:

- diagnostics from parsing, name resolution, kind checking, type checking,
  exhaustiveness checking, typed holes, and core verification;
- hover types and documentation for declarations, locals, pattern binders,
  literals, tuple delimiters and elements, list syntax, and operators;
- completion for local bindings, imports, modules, declarations, constructors,
  methods, Prelude names, and keywords;
- go to definition, find references, document highlights, document symbols,
  workspace symbols, and clickable module imports;
- signature help, selection ranges, and folding ranges;
- semantic highlighting with incremental updates;
- optional inlay hints for inferred signatures and local types;
- code actions for typed holes, missing imports, missing instance methods, and
  inserting an inferred top-level signature;
- semantic rename for supported resolved declarations;
- whole-document formatting and structural range formatting through the
  canonical Solveig formatter.

## Completion in expressions and module headers

Completion follows the meaning of the cursor's syntactic context. In an
expression, it includes only names that can be referenced there: function
parameters, pattern and `do` binders whose scope has begun, current-module
declarations, imported names, constructors, class methods, and expression
keywords. For example, while editing

```solveig
add x1 = x
```

completion after the final `x` includes `x1`. A binder from a different arm,
a later `do` statement, or a function body that has already ended is not in
scope. After a qualifier such as `channel.`, the result is restricted to that
module or import alias rather than mixed with unqualified names.

Module headers have a different namespace. After `import std.`, completion
steps through available module path segments such as `channel` and `http`.
Inside a selection such as

```solveig
import std.channel(newChan, )
```

it offers selectable exports of `std.channel`; it does not mix in Prelude
keywords or exports from another standard-library module. The same rule
applies to `reexport`. `export (...)` and `private (...)` instead offer legal
entities declared by the current module. Names already present in the same
selection are omitted.

Selections use Solveig's entity rules. A data constructor is exposed through
its owning type, as in `Widget(..)`, so completion offers `Widget` rather than
the constructor `MkWidget`. Likewise, selecting a class exposes its methods,
so the list offers the class name rather than each method separately. These
rules match name resolution; completion never proposes syntax that the
resolver would reject merely because that name exists in an internal table.

The server advertises `.`, `(`, and `,` as completion triggers. It also keeps
header completion available while the current selection name is only partly
typed and therefore temporarily fails resolution. In that state labels and
visibility come from parsed declarations and module APIs; type details are
added whenever checked metadata is available. Prefix and fuzzy filtering are
left to the editor client.

## Typed-hole suggestions

Write `??` where an expression is missing. The diagnostic shows the inferred
expected type and the bindings in lexical scope. When the checker can prove a
small fill from those facts, the editor offers it as a quick fix. For example:

```solveig
choose : Int -> String -> Int
choose number label = ??
```

`number` is a valid suggestion; `label` is not. The same type-directed
filtering applies inside explicit typeclass instance methods, including names
introduced by method patterns.

Suggestions are deliberately sound and conservative. A polymorphic function
application uses one consistent instantiation for its result and every
argument. Constructors are offered only when their owning type was imported
with constructors or is locally visible; an opaque import never leaks a
constructor into an edit. Candidates with unsolved class constraints, argument
types that would have to be guessed, or an unresolved expected result are not
offered. The diagnostic still remains useful in those cases, but the server
does not present a speculative edit as if it were known to typecheck.

## Project discovery

For an opened `.sv` file, the server walks upward and uses the nearest directory
containing `solveig.toml`. This makes nested packages independent even when a
broader parent directory is open in VS Code.

A bare file with no manifest is analyzed as a scratch project rooted at its
directory. Use a manifest for normal applications and libraries so entry
modules, dependencies, and package-qualified imports are unambiguous.

When a file changes in the editor, the server analyzes the in-memory text. You
do not have to save before diagnostics, hover, or completion update.

## Responsiveness and retained state

Compilation runs in one bounded worker lane, never on the protocol loop. A new
document revision cancels an obsolete check at the next compiler-owned phase or
module boundary. Hover and other read requests continue to use the last
completed immutable snapshot while that happens, and only the latest revision
may publish diagnostics.

Incremental compiler state normally survives edits. After a workspace session
has interned more than 32,768 distinct symbols, the server rebuilds that
workspace before the next check and reapplies every current in-memory overlay. This releases
identifiers that appeared only in superseded edits without changing source
ownership or requiring a save. A currently open project may itself contain more
than 32,768 symbols; it remains valid, but the server will choose a fresh check
over retaining that oversized interner into another revision.

## Library source and edit ownership

Path dependencies, Prelude, and standard-library source are available for
navigation. Hover, completion, definition, and references can cross package
boundaries.

Editor-generated mutations are more conservative:

- rename is refused when completing it would require editing non-local source;
- formatting is refused for dependency and compiler-library files;
- code actions do not return edits for dependency or compiler-library files.

This is an IDE ownership rule, not a filesystem permission. You can update a
library on disk. Open an ordinary path dependency as its own project when you
want local refactors there. The shipped Prelude and `std` source remain
protected from generated edits and can be changed manually in a checkout or a
custom `SOLVEIG_LIB` tree.

## Settings

`solveig.server.path`
: Absolute path to the `solveig` executable. Leave empty to use `PATH`.

`solveig.inlayHints.enabled`
: Shows inline inferred types. It is off by default; hover and diagnostics are
  unaffected.

`solveig.diagnostics.inferredSignatures.enabled`
: Shows hints for top-level definitions without written signatures and offers
  an insertion action when available. It is on by default.

`solveig.formatting.lineWidth`
: Sets the formatter's maximum line width. It defaults to 100 and is the only
  formatter style option.

## Useful commands

- **Solveig: Restart Server** restarts the language-server process.
- **Solveig: Show Output** opens extension and server status output.
- **Solveig: Show Trace** opens the language-server trace log.
- **Solveig: Show Type at Cursor** requests the type at the active position.
- **Solveig: Format Document** runs the standard VS Code document-formatting
  action for the active Solveig file.

VS Code's `editor.formatOnSave` setting works with the advertised formatting
provider; the extension does not implement a separate save hook. See the
[formatting guide](formatting.md) for editor configuration, range behavior,
and CI usage.

By default the server trace file is `solveig-lsp.log` in the operating system's
temporary directory. Set `SOLVEIG_LSP_LOG` before starting VS Code to choose a
different path.

## Troubleshooting

**The extension activates but language features do not appear**

Run `solveig --help` in a terminal, then use **Solveig: Show Output**. If VS Code
has a different `PATH`, set `solveig.server.path` explicitly and restart the
server.

**Imports or dependencies are missing**

Check which `solveig.toml` is nearest to the open file. Confirm that dependency
paths are relative to that manifest and that imports use each dependency's
declared package name.

**Prelude or `std` navigation opens unexpected source**

Check `SOLVEIG_LIB`. It must point to the directory containing both
`prelude/solveig.toml` and `std/solveig.toml`. Without the override, an installed
`lib/` beside the executable wins; otherwise the binary's embedded source is
used.

**Rename is refused**

The declaration has references in source the current project does not own, or
the declaration itself is non-local. Open an ordinary dependency as its own
project or perform the cross-package edit manually.

**Formatting returns no edits**

The source is already canonical, has a parser error, is non-local, or a range
selection does not touch exactly one top-level definition. See the Problems
panel and [formatting guide](formatting.md).

**A hover is less detailed inside a class declaration**

Class names and method signatures have semantic hover. Local-variable hover is
most complete in ordinary function and explicit instance-method bodies.
