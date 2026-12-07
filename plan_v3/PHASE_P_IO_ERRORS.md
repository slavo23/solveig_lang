# Phase P — Bifunctor IO and the error model

Requires H (type aliases) and I. Precedes J, because the concurrency phase must
be written against the final error model.

This is a **breaking language change**: every IO signature in the prelude,
examples, docs and goldens changes in the same phase.

Reference: THEORY.md §IO. The design mirrors ZIO's three channels and Haskell's
`bracket` discipline, adapted to a language without existential types.

## The model (decision 24)

`IO e a` — an action that may fail with `e` or succeed with `a`.

- `Monad (IO e)` — partial application of a two-parameter constructor in an
  instance head, which already works (`instance Functor (Pair e)` exists).
- `type Task a = IO IOError a` in the prelude; `main : Task ()`.
- Infallible actions use `IO Never a`; `Never` is an empty data declaration
  (**check whether the language allows one; if not, adding it is P1**), and the
  exhaustiveness checker should treat a `Never` scrutinee as vacuously covered.

Three channels, kept distinct in implementation and documentation:

1. **Typed errors** — in the signature, propagated by `bind`, handled with
   `catchError : IO e a -> (e -> IO f a) -> IO f a` and
   `mapError : (e -> f) -> IO e a -> IO f a`. Ordinary values; no unwinding.
2. **Defects** — division by zero, explicit `error : String -> a`, stack or
   heap exhaustion. Not in the type. Unwind the continuation stack to a scope
   boundary; catchable only by an explicit `catchDefect`-style combinator;
   normally fatal to the thread. **Incomplete matches are not defects** —
   TC0016 catches them at compile time.
3. **Interruption** — `killThread`, `timeout`, `race` losers. Delivered at safe
   points (I5). Not catchable as an ordinary error, but `bracket` must release.

## Tasks

### P1 `Never` and empty data declarations
Check whether `data Never` is accepted; if not, allow constructor-less data
declarations, make exhaustiveness treat them as vacuously covered, and add a
test that `case (x : Never) of {}` checks.

### P2 `IO e a` in the compiler
- `IO` becomes kind `* -> * -> *` in `PrimTys`; update kind inference, the
  checker's IO handling, and `main`'s expected type.
- The VM's `IoAction` gains a failure representation for typed errors so
  `bind` short-circuits without unwinding.
- Goldens will change en masse; that is expected and authorized by this task.

### P3 Prelude migration
- `Monad (IO e)`, `Functor (IO e)`, `Applicative (IO e)` instances.
- `type Task a = IO IOError a`; `IOError` closed ADT covering every failing
  primitive (extend as Phase L adds more; never a lazy `OtherIOError` default).
- `catchError`, `mapError`, `orElse`, and `bracket`/`finally` over defects and
  interruption.
- Update every example, doc and golden.

### P4 Defects
- `error : String -> a`, division by zero, exhaustion → defect representation
  in the VM; unwinding via continuation frames (`IoFrame::Scope`).
- `catchDefect` at a scope boundary; a defect in a spawned thread reports and
  kills that thread only.
- Tests: each defect kind caught at a boundary; `bracket` releases on a defect.

### P5 Documentation
`docs/errors.md`: the three channels, when to use which, why incomplete matches
are not runtime errors, and worked examples. This document is the thing that
stops the model blurring later.

## Exit criteria
- `IO e a` throughout; `Task` alias in use; every example and golden migrated.
- Three channels implemented and documented with tests for each.
- `docs/errors.md` written.
