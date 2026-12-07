# Phase O — Performance

Requires J (so the language is feature-complete enough that benchmarks reflect
real programs). Everything here is measured; nothing here is done on intuition.

Realistic target, so expectations are calibrated: a well-built bytecode
interpreter for a strict functional language with a generational GC lands
roughly 3–10× slower than idiomatic C — comparable to stock Lua, well ahead of
CPython. Closing further needs a JIT, which is out of scope (decision 12).

References: THEORY.md §Performance. Key ones: Ierusalimschy, de Figueiredo,
Celes, "The Implementation of Lua 5.0" (register machine rationale); Ertl &
Gregg on superinstructions and dispatch; the GHC specialization literature for
dictionary removal.

## O1 Benchmark suite (do this first)

- `benches/` covering: allocation-heavy, arithmetic-heavy, closure/higher-order
  heavy, pattern-match heavy, string/bytes heavy, IO-heavy, and channel
  throughput.
- Record baselines in `docs/benchmarks.md`, with the machine and the method.
  Every later task in this phase reports against them.
- Adding `criterion` needs owner approval (CODE_GUIDE §14); a simple
  timing harness is acceptable and avoids the dependency.
- **No optimization task in this phase may be marked done without before/after
  numbers in its PROGRESS entry.**

## O2 Dictionary specialization

The largest single win available, and cheap because Phase C already computes
the information.

- When a call's evidence tree (`Ev::Inst(...)`) is **fully concrete** — no free
  evidence variables — the exact method at the exact type is known at compile
  time. Lower it to a direct call to the instance method rather than a
  dictionary projection through a closure.
- For known prelude instances on primitive types (`Num Int`, `Ord Int`,
  `Eq Char`, …), lower further to the primitive instruction directly. `x + y`
  on `Int` should emit an add, not a dictionary access.
- Implemented as a lowering pass reading existing evidence; no new analysis.
- Tests: a golden showing the emitted bytecode for `Int` arithmetic contains no
  dictionary projection; behavior goldens unchanged; the arithmetic benchmark
  improves substantially (expect a large multiple, not a few percent).

## O3 Specialization of constrained functions [measure first]

- After O2, measure how much dictionary-passing remains. If a meaningful
  fraction, specialize constrained functions at concrete call sites, with a size
  budget to avoid code explosion.
- **Skip this task if O2's measurement shows little residue.** Record the
  measurement either way.

## O4 Interpreter dispatch hygiene

- Opcode enum `#[repr(u8)]`; instruction fetch without bounds checking on the
  hot path (with `debug_assert`, matching the existing `Heap::get` pattern).
- **Global slot inline cache**: once a global is forced, the slot-state check on
  every `LoadGlobal` is pure overhead. Patch the instruction after first force.
- Closures with no free variables should be static values, not allocations.
- `const { assert!(size_of::<Value>() <= 16) }` and the same for `Instr`, so a
  silent size regression on a hot type is caught.
- Each item reported separately with numbers.

## O5 Superinstructions [measure first]

- Fuse common instruction pairs and triples (load-load-binary,
  load-constant-binary, load-call) into single opcodes. Dispatch overhead
  dominates in a stack machine.
- Derive the fused set from **profiling the benchmark suite**, not from
  guessing.

## O6 `smallvec` on hot small collections [measure first]

- Predicate args, quantifier lists, closure captures, application spines are all
  tiny heap-allocated `Vec`s. Requires benchmark numbers in the PROGRESS entry.

## Cancelled

- **Register machine — cancelled** by owner decision. A stack machine stays.
  Consequently **ANF is cancelled too**: its remaining rationale was
  register allocation, and none of green threads, precise rooting or safe-point
  placement needs it (the operand stack is already an explicit, scanned root).
  Do not reintroduce either without an owner decision recorded in DECISIONS.md.
- **NaN-boxing / pointer tagging — not scheduled.** It would halve `Value`, but
  it obscures the code and conflicts with CODE_GUIDE §4's rule against data in
  id bits. Only with a profile showing `Value` size dominates, and an owner
  decision.

## Exit criteria
- Benchmark suite exists with recorded baselines and per-task deltas.
- O2 landed with a large measured improvement in arithmetic-heavy code.
- O4 landed. O3, O5 and O6 either landed with numbers or were explicitly
  skipped with the measurement that justified skipping.
- No task in this phase is marked done without before/after numbers.
