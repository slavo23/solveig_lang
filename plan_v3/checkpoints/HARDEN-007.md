# HARDEN-007 checkpoint

Implementation and validation are complete. Four reusable fuzz harnesses cover
arbitrary decoded parser bytes and syntax-depth boundaries, freely malformed
bytecode at the verifier boundary, structure-aware corruptions spanning every
`BytecodeErrorKind`, and checked source through verification and VM execution.
The stable adversarial tier replays every committed seed and runs fixed-seed
channel and virtual-timer models plus gated IO cancellation during explicit GC,
normally and under GC stress.

Pull-request CI owns complete, adversarial, formatting, strict Clippy,
stale-snapshot, and RustSec gates. Weekly/manual Linux CI owns four bounded
libFuzzer campaigns, x86_64 AddressSanitizer VM models, and pure-syntax Miri.
`docs/testing.md` states the exact commands, budgets, hermetic corpus rules, and
unsupported platform/tool combinations. Raw bytecode is never executed.

Focused stable tests, the full VM GC-stress suite, the complete repository gate,
strict workspace and fuzz Clippy, both formatters, diff hygiene, and the
fingerprint-bound `compiler` profile pass. A local parser mutation campaign ran
2,909 inputs in 11 seconds and exposed two harness-assumption defects that are
now fixed. The remaining nightly-only campaigns are encoded in scheduled CI;
no global toolchain state is required by the deterministic developer gate.

Next: HARDEN-008 — Production-readiness audit.
