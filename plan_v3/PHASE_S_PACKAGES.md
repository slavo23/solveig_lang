# Phase S — Packages, prelude as a library, and a standard library

Requires Phase R. Turns the compiler-special prelude into an ordinary
implicitly-imported package, and makes external libraries possible.

**Motivation, honestly stated.** The prelude's IDE problems had two causes. The
hover heuristics (fixed in R9) explain the *quality* problems. The remaining
*categorical* failure is structural: `mk_virtual_prelude_file` registers prelude
modules under the fake path `<compiler-prelude>/prelude.list.sv`, which is not
absolute, so `Url::from_file_path` fails and `uri_for_file` returns `None`
silently. Goto-definition into `map` cannot open anything. On top of that,
prelude-ness is decided by string-matching the module name, and
`is_compiler_prelude_module` is consulted in six places, so the prelude lives on
a parallel code path that every module-iterating feature must remember.

Do not adopt packages *to fix IDE bugs* — R fixes those. Adopt them because you
want libraries, and take the prelude cleanup as the side benefit.

## Architecture

New crate **`solveig-package`**, beside `solveig-base`, depending only on it.
It owns manifests and package layout; it does not parse Solveig source.

```
Package { id: PackageId, name, root: Utf8PathBuf, kind, modules, deps }
PackageKind { Local, Implicit, Dependency }
```

Every `ModuleFile` gains a `PackageId`. Then:

- **`is_compiler_prelude_module` disappears.** What the code actually wanted was
  two orthogonal package properties: *auto-imported* (`Implicit`) and *mine to
  edit* (`Local`). Both become data, not a name match.
- **Caching becomes per-package.** A package whose sources have not changed is
  reusable; the prelude falls out of that rule naturally and `PreludeCache` is
  deleted. Dependencies get cached too, which today they would not.
- **Read-only-ness is a package property** the LSP honours: hover and
  goto-definition work in dependency files; rename, code actions and formatting
  refuse.

## Tasks

### S1 `solveig-package`: manifest and layout
- `solveig.toml`: `[package] name, version`; `[dependencies]` as path entries;
  `[language]` for language-specific configuration (the owner wants compiler
  settings here — at minimum: entry module, and any future warning
  configuration; keep the set small and documented).
- Parse with `toml` + `serde`. Unknown keys are an error, not ignored — a typo
  in a manifest should be reported, not silently dropped.
- Project root detection changes from ad-hoc directory probing to "nearest
  ancestor containing `solveig.toml`", with the single-file fallback retained
  for editors opening a bare `.sv`.
- Tests: manifest round-trip, missing manifest, unknown key, cyclic path
  dependency, single-file mode with no manifest.

### S2 Prelude and stdlib ship beside the binary
- Sources move to a `lib/` directory installed alongside the executable:
  `lib/prelude/`, `lib/std/`.
- Search order: `SOLVEIG_LIB` env override → path relative to
  `std::env::current_exe()` → embedded copy as a last-resort fallback so a bare
  binary still compiles. Record the resolved path in `tracing` at startup; a
  wrong `lib/` is otherwise a baffling failure.
- Prelude modules now have **real absolute paths**, so `uri_for_file` succeeds
  and goto-definition into `map` opens the file read-only.
- `just install` and the packaging docs must place `lib/` correctly.
- Tests: goto-definition into a prelude symbol yields a `Location` with an
  openable URI; diagnostics in a prelude file (deliberately broken via
  `SOLVEIG_LIB` pointing at a fixture) are published.

### S3 `PackageId` through the pipeline
- Add `PackageId` to `ModuleFile`, module APIs and the module table. Replace
  every `is_compiler_prelude_module` call with the appropriate package property.
- Per-package caching replaces `PreludeCache`.
- Module naming keeps the current convention: **the package name is the first
  path segment** (`prelude.list`, `std.map`, `myapp.core`). Two packages cannot
  claim the same first segment; that is a manifest error.
- Tests: a path dependency's modules are importable; a dependency's cache
  survives edits to the local package; a package-name collision errors.

### S4 stdlib split
- `prelude` is the auto-imported package and stays small and stable. `std` is
  importable but not automatic.
- Move what does not belong in an always-imported namespace out of `prelude.*`
  into `std.*`. Decide the split explicitly and record it: the test is "would
  every program want this name in scope?"
- Breaking change; update examples, docs and goldens in the same task.

### S5 Read-only semantics in the IDE
- `solveig-ide` learns package kind: rename refuses to touch non-`Local`
  packages (and refuses entirely if a rename would need to), code actions are
  filtered, formatting refuses. Hover, goto-definition, references and
  completion work everywhere.
- Tests: rename spanning a dependency is rejected with a clear message;
  formatting a dependency file is refused.

### S6 Documentation
`docs/packages.md`: manifest reference, layout, dependency resolution (path
only), the `lib/` search order, the prelude/std split, and what is deliberately
absent (no registry, no version resolution, no lockfile — Backlog).

## Exit criteria
- `solveig.toml` drives project detection; path dependencies work.
- Prelude and std ship in `lib/` with real paths; goto-definition into the
  prelude opens a file.
- `is_compiler_prelude_module` and `PreludeCache` are gone; caching is
  per-package.
- prelude/std split done; examples and docs updated.
- Read-only semantics enforced in the IDE.
