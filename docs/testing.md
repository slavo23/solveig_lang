# Testing Solveig

Solveig separates quick compiler feedback from comprehensive application and
platform validation. The separation is about scheduling, not importance: the
complete gate remains mandatory before a change is finished.

## The fast path

Run this while changing the compiler, runtime, formatter, or libraries:

```sh
cargo test
```

This runs the fast compiler conformance target owned by the root package. The
runner uses small test-owned programs from `tests/golden/`, checks successful
execution and failures from the parser through the type checker, and includes a
verified CLI smoke test. When changing an individual crate, also run its focused
unit tests with `cargo test -p <crate>`; the complete gate below runs every
crate's units automatically.

Conformance cases share one explicit `Compilation` only to reuse immutable
Prelude and standard-library artifacts. Each case replaces the complete local
entry source, receives fresh checked local artifacts and a fresh VM, and
reports independently. A separate regression compares a reused compilation
with a cold compilation so cache reuse cannot silently change semantics.

The equivalent repository command is:

```sh
cargo xtask test fast
```

## Focused comprehensive tiers

Use the smallest tier that owns the behavior you changed:

```sh
cargo xtask test host
cargo xtask test ide
cargo xtask test examples
cargo xtask test stress
cargo xtask test adversarial
```

- `host` covers runtime goldens, files, processes, HTTP, TLS, and formatter CLI
  behavior that crosses an operating-system boundary.
- `ide` covers retained compilations, overlays, editor queries, and the full
  LSP protocol-adapter suite.
- `examples` executes the user-facing applications, including the deliberate
  512-by-512 ray-tracer capacity regression.
- `stress` runs VM GC stress and the explicitly ignored 1,000-edit LSP
  endurance scenario.
- `adversarial` runs the deterministic parser/bytecode corpus and the VM
  scheduler, channel, timer, interruption, GC, and cancelled-IO models both
  normally and with `SOLVEIG_GC_STRESS=1`.

All required non-stress coverage runs with:

```sh
cargo xtask test all
```

This command enables every test feature in one Cargo invocation. It runs the
fast workspace suite, the complete comprehensive integration suite, and the
full LSP suite without compiling three feature graphs sequentially. It is the
pre-completion gate and the command CI should invoke.

Stress remains conditional: run it when a change affects the VM, heap, retained
IDE state, or another boundary named by the planning records. It deliberately
trades feedback time for repeated-state and collector pressure.

## Where a new test belongs

Prefer the lowest layer that can prove the property:

1. A pure algorithm or representation invariant belongs beside its owning
   crate as a unit test.
2. A language rule belongs in the compiler-owned conformance or diagnostic
   corpus as the smallest source that distinguishes correct behavior.
3. One tiny test-owned package proves the complete CLI pipeline. Do not use an
   example application as the only coverage for a language rule.
4. Filesystem, process, socket, TLS, and other host contracts belong in the
   hermetic host tier. Use temporary directories and loopback services, never
   the public network.
5. Editor derivation belongs in the IDE tier; protocol conversion belongs in
   the LSP crate.
6. Examples prove that the documented application still works, but may evolve
   without redefining compiler semantics.
7. Large capacities, 1,000-edit workloads, fuzzing, and GC pressure belong in
   stress or scheduled CI.

Tests must use fixed seeds, virtual time where the scheduler provides it,
loopback networking, exact outputs or structured diagnostics, and no sleeps as
synchronization. A slow test should expose its reason in its tier rather than
making every edit pay for an application-scale workload.

## Adversarial validation

The repository has two complementary adversarial layers. Deterministic tests
must be useful on every machine and on every pull request. Mutation campaigns
run for a fixed budget in scheduled CI and can discover new corpus entries for
the deterministic layer.

| Boundary | Deterministic contract | Scheduled mutation contract |
| --- | --- | --- |
| Source parser | Arbitrary bytes are decoded explicitly and must not panic the parser; structured UTF-8 source within the accepted nesting limit must reconstruct losslessly; parenthesis and list nesting exercise one below, at, and one above that limit. | `parser_lossless`, at most 8 KiB per input. |
| Bytecode verifier | A malformed generator varies every metadata table and instruction family; a structure-aware generator reaches every `BytecodeErrorKind` from an otherwise valid program. Neither target executes unverified code. | `bytecode_verifier_malformed` and `bytecode_verifier_structured`, at most 8 KiB per input. |
| Verified source-to-VM path | Small checked source programs pass through the complete compiler and execute only after verification. | `vm_pipeline_no_panic`, at most 8 KiB per input. |
| Scheduler state | Fixed-seed channel traces are checked against a FIFO/close reference model. Fixed-seed virtual timers and interruption are checked against deadline/process ordering. Repeated collections preserve roots while a gated worker request is blocked, cancelled, and reaped. | VM model tests run under AddressSanitizer; GC stress repeats the deterministic model locally and in pull-request CI. |

Committed seeds live under `fuzz/corpus/<target>/`. They contain no random
timestamps, machine paths, public hosts, or downloaded data. New crash or
coverage-improving inputs should be minimized before they are committed.

Run the deterministic campaigns with:

```sh
cargo xtask test adversarial
```

To reproduce the scheduled mutation budget, install `cargo-fuzz`, use a
nightly toolchain, and run each target independently:

```sh
cargo +nightly fuzz run parser_lossless -- -max_total_time=60 -timeout=5 -max_len=8192
cargo +nightly fuzz run bytecode_verifier_malformed -- -max_total_time=60 -timeout=5 -max_len=8192
cargo +nightly fuzz run bytecode_verifier_structured -- -max_total_time=60 -timeout=5 -max_len=8192
cargo +nightly fuzz run vm_pipeline_no_panic -- -max_total_time=60 -timeout=5 -max_len=8192
```

`-max_total_time` bounds each campaign, `-timeout` bounds one generated input,
and the workflow job has a final 20-minute wall-clock ceiling. A timeout is a
failure, not an instruction to skip the input.

## CI schedule and platform support

`.github/workflows/ci.yml` runs the complete repository gate, deterministic
adversarial tier, strict formatting and Clippy checks, and a RustSec advisory
scan on every push and pull request. `.github/workflows/hardening.yml` runs the
four fuzz targets, the VM model tests under AddressSanitizer, and the pure
syntax suite under Miri every Monday and on manual dispatch.

The specialized tools have deliberate platform boundaries:

- The project supports the AddressSanitizer job on nightly Rust for
  `x86_64-unknown-linux-gnu`. Apple Silicon and Windows are not claimed by this
  gate; their ordinary deterministic suites remain required.
- Miri owns the pure `solveig-syntax` library suite. The VM's worker threads,
  sockets, TLS provider, and host process APIs are outside Miri's supported
  execution model and are covered by hermetic runtime tests, fuzzing, GC
  stress, and AddressSanitizer instead.
- The libFuzzer jobs use nightly Rust on Linux. A developer without that
  toolchain can still run the committed corpus through
  `cargo xtask test adversarial` on stable Rust.

Advisory scanning is dependency metadata validation, not proof that host input
is safe. Run it locally after installing `cargo-audit` with:

```sh
cargo audit --deny warnings
cargo audit --deny warnings --file fuzz/Cargo.lock
```
