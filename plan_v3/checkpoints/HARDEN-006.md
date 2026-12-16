# HARDEN-006 checkpoint

The implementation slice is coherent and focused LSP validation is green.
`ServerState` now owns only lightweight document inputs and completed immutable
snapshots; a separate compiler state is entered through one Tokio semaphore and
`spawn_blocking`, so the current-thread protocol loop never runs compilation.
Superseded debounce tasks are aborted, the one active blocking check observes
the monotonic revision through `Compilation::check_cancellable`, and safe
cancellation points exist around frontend phases and between module resolution
and typechecking steps. Only the current revision can install a snapshot or
publish diagnostics.

Changed code is in `solveig-driver`'s compilation/frontend orchestration and
`solveig-lsp`'s server/workspace ownership, tests, and Tokio feature set. The
new deterministic server test blocks compiler entry, proves hover is served
from the last completed snapshot, issues 32 replacement revisions, and proves
the active-plus-latest topology remains bounded and only the latest revision
finishes. Evidence: `cargo check -p solveig-driver` passed; `cargo check -p
solveig-lsp --features ide-tests` passed; the focused concurrency test passed;
the full focused LSP suite passed with 37 active tests, its isolated child test,
and one endurance tier ignored as designed.

Strict Clippy passes for both changed crates. The first LSP pass caught a
needlessly owned close path and a test mutex guard held across an await; both
were replaced with a borrowed path and deterministic two-barrier worker block.
The focused driver regression also passes, and the explicit 1,000-edit retained
state test passes in 212.92 seconds. ARCHITECTURE, TYPE_REGISTRY, and Decision
#183 now record the off-thread compiler lane and cancellation contract.

Remaining work: run the fingerprint-bound `lsp-retained` profile, append the
final evidence to PROGRESS, and finish the task state transition. Exact next
action: run `cargo xtask agent verify` and fix any full-suite failure without
weakening a gate.
