# HARDEN-002 checkpoint

Implementation and validation are complete. `solveig-syntax` now owns
one `MAX_SYNTAX_NESTING = 128` budget shared by mutually recursive expression,
pattern, and type parser entry points. The outer parsed category is level one,
so 127 nested parentheses around an atom are accepted and 128 are rejected.
Flat applications, operator chains, declarations, and collection elements
remain iterative and do not consume one level per item.

Crossing the boundary returns `PAR0001` with the stable message `syntax nesting
exceeds the supported maximum of 128`. Recovery preserves the complete source
in a balanced lossless CST. The formatter retains its existing refusal policy
for parse errors, and compiler and IDE entry points receive bounded recovered
frontend state rather than a native stack overflow. Decision #179 records why
later passes do not add independent limits.

Focused evidence:

- `cargo test -p solveig-syntax parser::tests -- --nocapture`: 8 passed,
  including expression/type/pattern boundaries, exact reconstruction, and the
  20,000-parenthesis reproducer.
- `cargo test --test conformance
  syntax_nesting_boundary_is_a_controlled_parse_error -- --nocapture`: passed.
- `cargo test --features comprehensive-tests --test integration nesting --
  --nocapture`: 3 passed, covering IDE survival, boundary formatter
  idempotence, and adversarial formatter failure without aborting.

The complete `compiler` profile passes: `cargo xtask test fast` (5/5
conformance tests), `cargo xtask test all` (including 163/163 comprehensive
integration tests, 44/44 syntax tests, and every workspace unit/LSP suite),
`cargo fmt --all -- --check`, strict all-target/all-feature clippy, and
`git diff --check`. No `.snap.new` file exists. GC stress and benchmarks are
not applicable because this slice changes frontend parsing, tests, and
documentation only.

Next action: record the validation certificate with `cargo xtask agent verify`
and finish HARDEN-002 without editing the verified tree.
