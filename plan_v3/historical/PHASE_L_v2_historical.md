# Phase L — IO depth: handles, bytes, environment, network

Requires Phase J (exceptions and the blocking-IO offload). May run before or
alongside Phase K with owner approval.

Goal: enough IO that Solveig is genuinely general purpose — CLI tools, data
processing, and simple network services.

Rules for every task in this phase:

- Every new primitive that can fail maps to a specific `IOError` variant
  (J3). No `OtherIOError` as a default.
- Every blocking primitive goes through the I6 offload path; nothing blocks
  the scheduler.
- Every primitive is added to `docs/io.md` with its exact semantics
  (encoding, buffering, error cases, platform differences) in the same task.
- Every primitive gets at least one golden case with deterministic inputs.

---

## L1 Handles and streaming

- `Handle` as a compiler-known abstract type; runtime object holding an OS
  file/stream plus a buffer.
- `openFile : String -> IOMode -> IO Handle` with
  `IOMode = ReadMode | WriteMode | AppendMode | ReadWriteMode`;
  `hClose`, `hFlush`.
- `hGetLine : Handle -> IO String`, `hGetContents : Handle -> IO String`
  (whole rest of stream — document that it is strict, unlike Haskell's lazy
  version), `hPutStr`, `hPutStrLn`, `hIsEOF`.
- Standard handles: `stdin`, `stdout`, `stderr` as values, so existing
  `printLine`/`readLine` become thin wrappers.
- Buffering: `BufferMode = NoBuffering | LineBuffering | BlockBuffering Int`,
  `hSetBuffering`. Default: line buffering for terminals, block otherwise —
  document, and make the existing flush-per-write behavior a consequence of
  the default rather than hardcoded.
- Handle lifetime: closing twice, using a closed handle, and dropping a handle
  without closing (does GC close it? Recommended: **no** — require explicit
  close or `withFile`, document loudly, and provide `withFile` in the prelude
  via `bracket`).
- Tests: read a file line by line; write and read back; EOF behavior;
  operations on a closed handle raise; `withFile` closes on exception.

## L2 Bytes

- `Bytes` as a compiler-known type backed by the existing byte arena
  (immutable, like `String`).
- `readFileBytes`, `writeFileBytes`, `hGetBytes`, `hPutBytes`.
- Conversions: `bytesToString : Bytes -> Result IOError String` (UTF-8 decode
  can fail — do not make this partial), `stringToBytes : String -> Bytes`,
  `bytesLength`, `bytesIndex`, `bytesSlice`, `bytesAppend`.
- Tests: round-trip a binary file byte-for-byte; invalid UTF-8 decodes to an
  error rather than panicking or replacing characters silently.

## L3 Environment and process

- `getEnv : String -> IO (Maybe String)`, `setEnv`, `getEnvironment`.
- `getProgName`, `getArgs` (already exists — keep the signature).
- `exitWith : Int -> IO a`, `exitSuccess`, `exitFailure`. Semantics: flush
  handles, kill other threads, exit with the code. Document the interaction
  with `bracket` (GHC's `exitWith` is an exception, so `bracket` handlers do
  run — recommended to match that).
- `getCurrentDirectory`, `setCurrentDirectory`, `doesFileExist`,
  `doesDirectoryExist`, `listDirectory`, `createDirectory`, `removeFile`,
  `renameFile`, `getFileSize`, `getModificationTime`.
- Subprocesses: `runProcess : String -> [String] -> IO ProcessResult` where
  `ProcessResult = { exitCode : Int, stdout : String, stderr : String }` for
  the simple case; streaming subprocess IO is deferred (log to Backlog).
- Tests: env round-trip; directory listing on a fixture; exit code propagation;
  a subprocess capturing output (use a portable command — `echo` via the
  shell is not portable; prefer invoking the test binary itself or a fixture
  script, and note platform constraints).

## L4 Time and randomness

- `getMonotonicTime : IO Int` (nanoseconds since an arbitrary origin — the
  correct clock for measuring durations), `getSystemTime : IO Int` (Unix
  epoch), `sleep` (already in J6).
- `newStdGen : IO StdGen`, plus pure `randomInt : StdGen -> Pair Int StdGen`,
  `randomRange`. Keep the generator **pure and explicit** (splittable state
  threaded by the user) so that programs stay deterministic and testable; only
  seeding is in IO. Document the algorithm (recommended: a small, well-known
  PRNG such as SplitMix64 or PCG — cite it; do not invent one, and do not
  claim cryptographic quality).
- Tests: monotonic time is non-decreasing; a fixed seed reproduces a fixed
  sequence (golden case).

## L5 Networking

- TCP only for v1: `listen : Int -> IO Socket`, `accept : Socket -> IO Socket`,
  `connect : String -> Int -> IO Socket`, `sendBytes`, `recvBytes`,
  `closeSocket`. UDP, TLS and DNS beyond basic resolution are out of scope —
  log to Backlog.
- All operations go through the offload path; a thread blocked in `accept`
  must not block the scheduler, and many threads must be able to block on
  different sockets simultaneously. **This is the point where a simple thread
  pool may stop being adequate** — if the worker pool cannot support many
  concurrent blocking sockets, introduce an event loop (`mio` or equivalent)
  as the IO backend. That is a dependency addition requiring owner approval
  and a DECISIONS entry; raise it before writing code.
- Tests: an echo server and client in the same program on a loopback port
  chosen by the OS (port 0), with the server in a spawned thread; a client
  connecting to a closed port raises the right `IOError`; concurrent clients.
- Example project: a tiny HTTP/1.0 server serving files from a directory,
  added to the golden runner with a scripted client.

## L6 Documentation and the general-purpose example

- `docs/io.md` complete: every primitive, its semantics, its error variants,
  its buffering and encoding behavior.
- One capstone example exercising the whole stack: e.g. a log-processing tool
  that reads files concurrently through a bounded channel, aggregates, writes
  a report, and handles missing files gracefully. Golden-tested.

## Exit criteria

- Handles, bytes, environment/process, time/random and TCP all implemented,
  documented and golden-tested.
- No blocking primitive blocks the scheduler; the many-concurrent-sockets test
  passes.
- `docs/io.md` complete; capstone example green.
