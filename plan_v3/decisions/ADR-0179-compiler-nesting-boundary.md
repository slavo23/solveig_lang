# ADR-0179 — Shared compiler nesting boundary

Date: 2026-12-09  
Status: accepted  
Task: HARDEN-002

## Context

The hand-written parser recursively follows source nesting for expressions,
patterns, and types. A source expression containing 20,000 pairs of
parentheses exhausted the native Rust stack before the formatter or compiler
could return a diagnostic. Those three syntactic categories are mutually
recursive, so independent per-category or per-pass limits would disagree at
mixed boundaries and expose later compiler traversals to trees that had passed
a different policy.

Flat source sequences such as application arguments, operator chains,
declarations, and collection elements are already parsed iteratively and do
not need an artificial item-count restriction.

## Decision

The parser owns one shared recursive syntax counter with a maximum of 128
levels. Every recursive expression, pattern, and type entry uses that counter,
including root pattern arguments. The outer parsed category is level one, so an
atomic expression can be surrounded by 127 pairs of parentheses. Crossing the
boundary returns `PAR0001` with the stable message `syntax nesting exceeds the
supported maximum of 128`.

Recovery retains the complete token stream in a balanced lossless CST while
the over-limit remainder is represented as invalid syntax. The formatter
continues its existing policy of refusing any source with parse diagnostics,
and the driver and IDE continue to consume the bounded recovered frontend
state. Later compiler passes do not add competing limits: no valid or recovered
source tree produced by the parser can contain a deeper recursive syntax path.

## Consequences

Adversarial nesting now costs bounded native stack and reports an ordinary
source error through CLI, formatter, and IDE entry points. Programs may rely on
the documented 128-level combined boundary, while arbitrarily long flat
constructs remain supported subject to ordinary memory limits. Raising the
boundary in the future is one policy change and must update the exported
constant, diagnostic documentation, and boundary tests together.
