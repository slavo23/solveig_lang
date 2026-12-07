# HARDEN-002 — Compiler nesting protection

## Outcome

Adversarially nested source receives a bounded diagnostic without aborting the
CLI, formatter, or language server.

## Scope

- Establish one shared nesting policy across parsing and recursive compiler
  traversals.
- Convert high-risk recursive walks to iterative worklists where appropriate.
- Add below-limit, at-limit, and over-limit tests for CLI, formatter, and IDE
  entry points.

## Acceptance criteria

- [ ] The 20,000-parenthesis reproducer cannot overflow the native stack.
- [ ] Limits produce a stable source diagnostic.
- [ ] Ordinary deep programs remain supported up to the documented bound.
- [ ] Parser recovery and formatter round trips remain correct.
- [ ] The `compiler` profile passes.
