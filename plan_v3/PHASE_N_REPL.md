# Phase N — REPL

Requires Phase I. Small phase; the scheduler and continuation machine do the
hard work, so this is mostly a driver and UX task.

## N1 Evaluation model

- `solveig repl` starts a session holding one `Compilation` (retained Session,
  cached prelude from G9) and one `Runtime`.
- Input forms: an expression (evaluated and shown), a definition (added to the
  session), an import, or a command (`:type`, `:info`, `:load`, `:reload`,
  `:quit`, `:help`).
- Definitions accumulate into a synthetic module that is re-checked
  incrementally; a redefinition shadows the previous binding rather than
  mutating it, so earlier definitions that captured the old one keep working —
  decide and document this, it is a real semantic choice.
- Multi-line input: continue reading while the parser reports an incomplete
  parse (the CST's error nodes make this detectable rather than heuristic).

## N2 Interruptible evaluation

The reason the REPL waits for Phase I.

- Ctrl-C during evaluation delivers an interruption at the next safe point,
  unwinds the process, and returns to the prompt. The session survives — no
  process exit, no lost definitions.
- A second Ctrl-C at the prompt exits.
- Uses exactly the interruption mechanism from I5's safe points; do not add a
  second one.
- Tests: interrupt a spinning pure loop; interrupt a long IO loop; verify
  session state is intact afterwards.

## N3 Display and errors

- Values shown via `Show` where an instance is solvable, with the structural
  fallback otherwise. **Once `Show` coverage is good, remove the fallback**
  (it is the "two ways to print" wart flagged in the surface-area review).
- Type errors, parse errors and runtime errors all render through the normal
  diagnostic path, with spans pointing into the entered text.

## N4 Editing experience

- Line editing, history (persisted to a state file), and completion of names in
  scope. Reuse the completion logic from H17 rather than writing a second one —
  if that requires factoring it out of the LSP crate into the driver, do that.
- A dependency will be needed for line editing (`rustyline` or similar): raise
  it as a DECISIONS entry with owner approval before adding.

## Exit criteria

- Expressions, definitions, imports and commands all work.
- Ctrl-C interrupts evaluation without losing the session, for both pure and IO
  loops.
- Completion and history work.
- `docs/repl.md` written.
