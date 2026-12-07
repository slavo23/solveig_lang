# HARDEN-006 checkpoint

Implementation has not started. The LSP uses a current-thread Tokio runtime and
calls synchronous `check_workspaces` inside a spawned async task. Once checking
starts, task abort cannot run until compilation returns. Begin by defining
compiler-worker ownership and revision cancellation semantics.
