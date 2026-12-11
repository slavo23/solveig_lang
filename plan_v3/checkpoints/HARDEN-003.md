# HARDEN-003 checkpoint

Decision #180 records the complete request-family shutdown contract. The VM's
streaming embedding boundary now transfers ownership of `Send + 'static`
streams. Dedicated input, stdout, and stderr workers prevent a blocked input
read from starving output; four finite general workers isolate owned
filesystem, DNS, entropy, HTTP, and handle work; the strict-process worker
remains scoped so cancellation still terminates and reaps its direct child.
Sockets and TLS retain their readiness-loop cancellation protocol.

Every terminal main outcome now interrupts and drains structured siblings.
Ordinary host calls without a portable cancellation primitive can be detached
without retaining VM values, heap references, caller borrows, or shared stream
ownership. Idle detached workers receive shutdown and have one shared 250 ms
flush grace period; a worker with abandoned work cannot delay runtime return.
Channel-backed capture preserves the owned boundary without adding shared VM
ownership or global mutable state.

Evidence is complete. A low-level gated-reader regression proves output still
progresses after a child has entered a never-returning host read and that the
runtime returns before the read is released. A comprehensive language-level
regression proves the same behavior through `spawn`, `readLine`, `sleep`, and
`printLine`. Normal VM tests pass (67 active, one child fixture ignored), the
release bytecode-verifier target passes (7), VM GC stress passes (67 active),
and the complete repository gate passes (5 conformance plus 164 integration
tests and every workspace unit/doc target). Repository-wide Rust formatting,
Clippy with warnings denied, and `git diff --check` pass; no `.snap.new` file
exists. No dependency, duplicate scheduler/timer, unbounded worker admission,
or global generator was added. Benchmarks were not run because no performance
claim is made.
