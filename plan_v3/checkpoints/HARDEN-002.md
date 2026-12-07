# HARDEN-002 checkpoint

Implementation has not started. The confirmed reproducer pipes an expression
with 20,000 nested parentheses into `solveig fmt --stdin` and exits with native
stack-overflow status 134. Begin by inventorying recursive entry points and
choosing one shared diagnostic budget; do not add independent per-pass limits.
