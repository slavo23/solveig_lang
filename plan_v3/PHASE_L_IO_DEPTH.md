# Phase L — IO depth

Requires P (error model) and J (offload path proven under load). Makes Solveig
genuinely general purpose.

Rules for every task:
- Every failing primitive maps to a specific `IOError` variant. No lazy
  `OtherIOError` default.
- Every blocking primitive uses I7's offload path.
- Every primitive is documented in `docs/io.md` in the same task, with its
  encoding, buffering, error cases and platform differences.
- Every primitive gets a golden case with deterministic inputs.

## L1 Handles and streaming
- `Handle` as a compiler-known abstract type. `openFile`, `IOMode`, `hClose`,
  `hFlush`, `hGetLine`, `hGetContents` (strict — document the difference from
  Haskell), `hPutStr`, `hPutStrLn`, `hIsEOF`.
- `stdin`/`stdout`/`stderr` as handles; existing `printLine`/`readLine` become
  wrappers.
- `BufferMode` and `hSetBuffering`; default line-buffered for terminals, block
  otherwise — the current flush-per-write becomes a consequence of the default
  rather than hardcoded.
- Lifetime: **GC does not close handles**; require explicit `hClose` or
  `withFile` (prelude, via `bracket`). Document loudly.
- Tests: line-by-line read; write and read back; EOF; closed-handle use raises;
  `withFile` closes on error and on interruption.

## L2 Bytes
- The compiler-known immutable `Bytes` type and pure conversions/inspection
  moved into J5 with owner approval (decision #95).
- `readFileBytes`, `writeFileBytes`, `hGetBytes`, `hPutBytes`.
- Tests: binary round-trip byte for byte; invalid UTF-8 errors rather than
  panicking or silently replacing.

## L3 Environment, filesystem, process
- `getEnv`, `setEnv`, `getEnvironment`, `getProgName`.
- `exitWith`/`exitSuccess`/`exitFailure`: flush handles, kill other threads,
  exit. Interaction with `bracket` — match GHC (handlers run); document.
- `getCurrentDirectory`, `setCurrentDirectory`, `doesFileExist`,
  `doesDirectoryExist`, `listDirectory`, `createDirectory`, `removeFile`,
  `renameFile`, `getFileSize`, `getModificationTime`.
- `runProcess : String -> [String] -> Task ProcessResult` capturing stdout,
  stderr and exit code. Streaming subprocess IO is Backlog.
- Tests: env round-trip; directory listing on a fixture; exit code propagation;
  a subprocess capturing output using a portable command (prefer invoking the
  test binary itself over shell built-ins; note platform constraints).

## L4 Time and randomness
- `getMonotonicTime` (nanoseconds, for durations), `getSystemTime` (epoch).
- `newStdGen : Task StdGen` plus **pure** `randomInt : StdGen -> Pair Int
  StdGen`, `randomRange`. Keep generator state explicit so programs stay
  deterministic and testable; only seeding is in IO.
- Use a published algorithm and cite it (SplitMix64 — Steele, Lea, Flood,
  OOPSLA 2014; or PCG — O'Neill 2014). Do not invent one; do not imply
  cryptographic strength.
- Tests: monotonic time non-decreasing; a fixed seed reproduces a fixed
  sequence as a golden.

## L5 Capstone example
A program exercising the whole stack: reads many files concurrently through a
bounded channel, aggregates, writes a report, handles missing files with
`catchError`. Golden-tested.

## Exit criteria
- Handles, bytes, environment/filesystem/process, time and randomness all
  implemented, documented and golden-tested.
- No blocking primitive blocks the scheduler.
- `docs/io.md` complete; capstone green.
