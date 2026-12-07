# HARDEN-004 checkpoint

Implementation has not started. Each process currently reserves capacity for
4,096 stack values and 512 continuations, the arena only appends, and finished
outcomes retain storage. The audit observed roughly 162 MB additional peak RSS
for 10,000 trivial threads. Begin with reproducible memory instrumentation and
identity-lifecycle invariants.
