# HARDEN-005 checkpoint

Implementation has not started. `SOLVEIG_HEAP_LIMIT` currently counts live
object slots, excluding variable payload storage, large byte/text values, big
integer allocations, process stacks, and most host buffers. Begin with an
ownership/accounting table and measurement tests before changing limit values.
