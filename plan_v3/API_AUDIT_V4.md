# V4 Prelude and standard-library public API audit

Status: completed, 2026-09-05. This inventory is the entry and exit audit for V4.
It records the external `export` surface, why each group exists, and concrete
migration work. Package-internal declarations are intentionally excluded unless
their representation leaks through an exported signature.

The audit checks four questions for every export:

1. Is this the final Haskell-style name for one distinct concept?
2. Is construction total or guarded by a meaningful smart constructor?
3. Does a resource carry the correct rank-2 scope and typed domain error?
4. Is the item an intentional low-level customization point rather than
   compatibility surface or implementation plumbing?

## Prelude

### `prelude.builtins`

- Retain the scalar and effect vocabulary: `Int`, `Float`, `Char`, `String`,
  `IO`, `Bool(..)`, `Maybe(..)`, `Either(..)`, `Tuple2(..)` through
  `Tuple8(..)`, `Never`, `IOErrorKind(..)`, `IOError(..)`, `Utf8Error(..)`,
  `Defect(..)`, and `Task`. These are the language's ordinary source-level
  types, not duplicated std wrappers.
- Retain `ThreadId`, `Chan`, `Bytes`, `Handle`, and `StdGen` as opaque
  capabilities used by the deliberate public thread/channel/byte/handle/random
  APIs. Retain `ioErrorKind`, `ioErrorOperation`, and `ioErrorMessage` as
  the non-representational inspection surface for opaque host failures.
- Retain `pureIO`, `bindIO`, `failIO`, `catchError`, `mapError`, `orElse`, and
  `error` as the minimal typed-IO/defect vocabulary. Retain `printLine`,
  `printStr`, and `readLine` as ubiquitous executable conveniences. Retain
  `appendString`, `even`, `odd`, `not`, `and`, and `or` as ordinary primitive
  operations used by the implicit Prelude instances and syntax.
- Resolved: `Socket` and `ChildProcess` are compiler-known types owned by the
  package-private `std.prim` module. Neither is exported by the Prelude or
  `std`; the scoped `std.net`, `std.tls`, and `std.process` facades are the only
  application boundary. No second wrapper representation was introduced.

### `prelude.function`, `prelude.list`, and `prelude.control`

- Retain `id`, `const`, `flip`, `(.)`, and `($)`: the small, conventional
  higher-order function vocabulary. Library code should use composition and
  low-precedence application when they remove nesting without hiding data flow.
- Retain `List(..)`, `map`, `filter`, `concat`, `append`, and `(++)`: one open
  strict linked-list representation plus conventional transformations. The
  named and operator append forms are intentional reading styles over one
  implementation.
- Retain `join`, `composeK`, `mapM`, `sequence`, `filterM`, `seqIO`, and
  `mapIO_`: generic monadic traversal plus explicitly sequential IO helpers.
  They do not imply concurrency and do not duplicate the structured `std.task`
  surface.

### `prelude.typeclasses`

- Retain `Ordering(..)`; `Eq`, `eq`, `notEq`; `PartialOrd`, `Ord`, `less`,
  `lessEq`, `greater`, `greaterEq`, `minOrd`, `maxOrd`, `clampOrd`, and
  `totalCompareFloat`; `Num`, `div`, `mod`, `subtract`, and `Fractional`.
  These are the locked algebra and explicit total-order exception for `Float`.
- Retain `Functor`, `(<$>)`, `Applicative`, `(<*>)`, `liftA2`, `applyRight`,
  `applyLeft`, `(<*)`, `(*>)`, `Monad`, `(>>=)`, `thenM`, and `(>>)`. Named
  methods support definitions and operator forms support readable pipelines;
  both route through the same class operations.
- Retain `Show`; `Semigroup`, `(<>)`; `Monoid`, `mconcat`; `Foldable`,
  `foldMap`; `Traversable`, `sequenceA`; and `Hashable`, `hash`. These are the
  complete V2 algebra, with no Rust-shaped duplicate vocabulary.
- `prelude.instances`, `prelude.algebra_instances`, and `prelude.show` export no
  terms. Their instances remain graph-wide behavior rather than importable
  helper functions.

### `prelude.prim`

Every remaining export is compiler plumbing used to implement the Prelude;
none is an additional recommended application API.

- Core control primitives: `bindIO`, `catchIO`, `catchDefectIO`, `finallyIO`,
  `maskIO`, `restoreMaskIO`, `pureIO`, `failIO`, `raiseDefectIO`, and `error`.
- Numeric/character primitives: `intAdd`, `intCompare`, `intDiv`, `intEq`,
  `intGe`, `intGt`, `intLe`, `intLt`, `intMod`, `intMul`, `intNeg`, `intSub`,
  `intToFloat`, `intToString`, `floatAdd`, `floatDiv`, `floatEq`, `floatGe`,
  `floatGt`, `floatLe`, `floatLt`, `floatMul`, `floatNeg`, `floatSub`,
  `floatToInt`, `floatToString`, `floatTotalCompare`, `charCompare`, `charEq`,
  `charToCodePoint`, `charToString`, `charsToString`, and `codePointToString`.
- Packed text primitives: `stringAppend`, `stringByteLength`,
  `stringByteSlice`, `stringCharAt`, `stringCharAtByte`, `stringCompare`,
  `stringEq`, `stringFindCharFrom`, `stringLength`, `stringSlice`,
  `stringStartsWith`, `stringToChars`, `stringTrimAscii`, and `stringsConcat`.
  `bytesEq` remains solely for the implicit Prelude `Eq Bytes` instance.
- Console primitives: `stdin`, `stdout`, `hFlush`, `hGetLine`, `hPutStr`, and
  `hPutStrLn`, which implement the ubiquitous `printLine`, `printStr`, and
  `readLine` conveniences.
- Resolved: all other byte, handle, filesystem, environment, process,
  concurrency, time, random, network, TLS, and HTTP primitives moved without
  changing builtin IDs to `std.prim`, whose empty export list makes them
  available to sibling `std` modules but not applications. `Socket` and
  `ChildProcess` moved with them. Diagnostics prove both old Prelude imports
  and direct `std.prim` imports are rejected.

## Standard library

### Strict data and collections

- `std.list`: retain `take`, `drop`, `takeWhile`, `dropWhile`, `zipWith`, `zip`,
  `reverse`, `range`, `rangeInclusive`, `length`, and `isEmpty`. These are total,
  stack-safe strict-list operations complementing the implicit Prelude.
- `std.vector`: retain opaque `Vector` with `empty`, `singleton`, `length`,
  `isEmpty`, `snoc`, `index`, `update`, `fromList`, and `toList`.
- `std.queue`: retain opaque `Queue` with `empty`, `singleton`, `length`,
  `isEmpty`, `enqueue`, `peek`, `dequeue`, `fromList`, and `toList`.
- `std.map`: retain opaque ordered `Map` with `empty`, `singleton`, `size`,
  `isEmpty`, `lookup`, `member`, `insert`, `delete`, `fromList`, `toAscList`,
  `keys`, and `values`.
- `std.set`: retain opaque ordered `Set` with `empty`, `singleton`, `size`,
  `isEmpty`, `member`, `insert`, `delete`, `fromList`, `toAscList`, `union`,
  `intersection`, and `difference`.
- `std.hashmap`: retain opaque persistent `HashMap` with `empty`, `singleton`,
  `size`, `isEmpty`, `lookup`, `member`, `insert`, `delete`, `fromList`,
  `toList`, `toAscList`, `keys`, `values`, and `union`. Unsorted traversal is
  deterministic but not key order; `toAscList` is explicit presentation order.
- `std.hashset`: retain opaque persistent `HashSet` with `empty`, `singleton`,
  `size`, `isEmpty`, `member`, `insert`, `delete`, `fromList`, `toList`,
  `toAscList`, `union`, `intersection`, and `difference`.

### Text, bytes, paths, and streams

- `std.text`: retain `stringToChars`, `charsToString`, `intToString`,
  `charToCodePoint`, `codePointToString`, `length`, `byteLength`, `isEmpty`,
  `charAt`, `slice`, `byteSlice`, `startsWith`, `stripPrefix`, `trimAscii`,
  `lines`, `splitOnce`, and opaque `TextBuilder` with `emptyTextBuilder`,
  `textBuilder`, `charBuilder`, `appendTextBuilder`, and `buildText`. Names state
  scalar versus byte units.
- `std.bytes`: retain `stringToBytes`, `bytesToString`,
  `bytesToStringReplacing`, `bytesLength`, `bytesIndex`, `bytesSlice`,
  `bytesAppend`, and opaque `BytesBuilder` with `emptyBytesBuilder`,
  `bytesBuilder`, `appendBytesBuilder`, and `buildBytes`.
- Resolved: `bytesSpanAny`, `bytesFindAny`, `bytesFindBelow`,
  `bytesSpanRange`, `bytesSliceToString`, and `bytesUtf8ValidPrefix` expose
  sentinel/offset-oriented parser plumbing, so they are package-internal.
  JSON and filesystem streaming retain the measured implementations; public
  fixtures now test those domain behaviors rather than the helpers. The two
  obsolete implementation-comparison benchmarks were removed and were not run.
- `std.path`: retain opaque `Path`, `PathError(..)`, `pathFromString`,
  `pathToString`, `currentPath`, `joinPath`, `(</>)`, `parent`, `fileName`,
  `extension`, `normalise`, `isAbsolute`, and `isRelative`. These are lexical
  path operations; filesystem effects remain in `std.fs`.
- `std.stream`: retain opaque `Stream`, open `StreamStep(..)` and
  `StreamError(..)`, `next`, `empty`, `singleton`, `unfold`, `map`, `mapError`,
  `filter`, `take`, `chunksOf`, `fold`, `forEach`, `toListLimited`, `fromList`,
  `fromText`, and `fromBytes`. Open steps are the intentional custom-consumer
  protocol; scopes and error types prevent resource and failure erasure.

### Parsing and JSON

- `std.parser`: retain `Position` plus its three accessors; `Consumption(..)`;
  `InputStep(..)`; `InputOps(..)` plus `nextInput`, `inputPosition`,
  `restoreInput`, and `describeInputToken`; opaque `ParseError` plus all six
  accessors; `ParseReply(..)`, opaque `Parser`, `foldReply`, `runParser`,
  `resume`, and `runComplete`. These are deliberate low-level extension points
  for custom token domains, not an accidental second parser.
- Retain parser construction/composition `succeed`, `mapResult`,
  `mapCustomError`, `andThen`, `applyParser`, `pair`, `keepRight`, `keepLeft`,
  `choice`, `attempt`, `cut`, `label`, `(<?>)`, `context`, `expected`,
  `customFailure`, `defer`, `anyToken`, `satisfy`, `token`, `tokens`,
  `tokensExact`, `endOfInput`, `manyFold`, `many`, `some`, `skipMany`,
  `optional`, `between`, and `separatedBy`.
- Retain `ListInput`, `TextInput`, `ByteInput`, and `StreamInput` with their
  constructors/ops/facades: `listInput`, `listInputOps`, `textInput`,
  `textInputOps`, `byteInput`, `byteInputOps`, `streamInput`, `streamInputOps`,
  `feedStream`, `finishStream`, `supply`, `finishReply`, `parseText`,
  `parseBytes`, `parseTokenList`, and `parseStream`; retain `renderError`.
- `std.json`: retain open `Json(..)`, `JsonPathElement(..)`, `JsonError(..)`,
  and `DecodeError(..)`; opaque `Decoder`, `FieldDecoder`, `Encoder`,
  `FieldEncoder`, and `VariantEncoder`; all exported decoder/encoder
  combinators; `decodeJsonValue`, `decodeJson`, `encodeJsonValue`, `encodeJson`,
  `parseJson`, `renderJson`, `renderJsonWith`, `renderJsonError`, and
  `decoderParser`. The open `Json` tree is an intentional value model, while
  codec internals remain opaque.
- Audit finding selected for the first V4 cleanup: `JsonNumber(..)` permits
  invalid RFC 8259 spellings and `JsonLimits(..)` permits ambiguous positional
  integers despite their validated/opaque contracts. Make both opaque; retain
  their existing accessors, add named immutable limit transformations and
  limit-aware number validation, and migrate all callers and diagnostics.

### IO, environment, processes, time, and randomness

- `std.io`: retain `IOMode(..)`, `BufferMode(..)`, `stdin`, `stdout`, `stderr`,
  `openFile`, `hClose`, `hFlush`, `hGetLine`, `hGetContents`, `hGetBytes`,
  `hPutStr`, `hPutStrLn`, `hPutBytes`, `hIsEOF`, `hSetBuffering`, and `withFile`
  as the explicit low-level handle boundary.
- Resolved: `readFile`, `readFileLimited`, `readFileBytes`,
  `readFileBytesLimited`, `writeFile`, `writeFileBytes`, `appendFile`, and
  `withFileByteStream` duplicate the final typed `std.fs` surface with weaker
  `String` paths and `IOError`; they have been removed from `std.io` after
  migrating applications, examples, tutorials, fixtures, and generated test
  projects to `Path`, `FsError`, and `std.fs`.
- `std.fs`: retain `FsError(..)`; strict and bounded `readFile`,
  `readFileLimited`, `readFileBytes`, `readFileBytesLimited`; ordinary/atomic
  `writeFile`, `writeFileAtomic`, `writeFileBytes`, `writeFileBytesAtomic`;
  `appendFile`, `appendFileBytes`; scoped `withFileByteStream`,
  `withFileTextStream`, `withFileLineStream`; and typed cwd/query/mutation
  operations `getCurrentDirectory`, `setCurrentDirectory`, `doesFileExist`,
  `doesDirectoryExist`, `listDirectory`, `createDirectory`, `removeFile`,
  `renameFile`, `getFileSize`, and `getModificationTime`.
- `std.env`: retain `EnvError(..)`, `getArgs`, `getEnv`, `getEnvOr`,
  `requireEnv`, `setEnv`, `getEnvironment`, `getProgName`, `parseEnvFile`,
  `loadEnvFile`, `loadEnvFileLimited`, and `loadEnvFileIfExists`. Dotenv is a
  bounded, non-shell parser and does not duplicate process configuration.
- `std.process`: retain opaque `Process`, `ProcessResult`, `ExitCode`, and
  `ProcessHandle`; open `ProcessError(..)` and `ProcessOutputPolicy(..)`; every
  named immutable request transformation/accessor; strict `runProcess`,
  `runProcessLimited`, `runProcessTimeout`; scoped `withProcess`, pipe streams,
  stdin operations, wait/termination; and `exitWith`, `exitSuccess`,
  `exitFailure`. Strict and scoped execution are two views of one host process
  machinery, not compatibility implementations.
- `std.time`: retain opaque `Duration`, `Instant`, and `SystemTime`; named unit
  constructors/conversions; `instantDifference`, `systemTimeDifference`,
  `systemTimeNanoseconds`, `sleep`, `getMonotonicTime`, `getSystemTime`, and
  `measure`. Clock domains and units never rely on an unlabeled public `Int`.
- `std.random`: retain `SecureRandomError(..)`, `mkStdGen`, `newStdGen`,
  `randomInt`, `randomRange`, and `secureRandomBytes`. Explicit immutable
  `StdGen` state is reproducible; secure host bytes are a separate effect.

### Concurrency and testing

- `std.channel`: retain `newChan`, `newBoundedChan`, `send`, `recv`, `tryRecv`,
  and `closeChan` as the one typed FIFO/backpressure mechanism.
- `std.thread`: retain `spawn` and `killThread` as explicitly documented
  low-level primitives. They are not aliases for structured ownership.
- `std.task`: retain `catchDefect`, `mask`, `finally`, `bracket`, `withThread`,
  `race`, `concurrently`, `timeout`, `ConcurrentError(..)`,
  `concurrentIOError`, `mapConcurrentlyBoundedOrdered`, and
  `mapConcurrentlyBoundedCompletionOrder`. Each has distinct lifetime,
  cancellation, error, or ordering semantics.
- `std.testing`: retain `TestFailure(..)`, opaque `Gen`, `assert`,
  `assertEqual`, `assertIO`, `assertWithResource`, `checkAll`, `failureMessage`,
  `generate`, `constantGen`, `mapGen`, `pairGen`, `chooseInt`, `listOf`, and
  `checkProperty`. Generators are explicit values and tests use the existing
  runner rather than global registration.

### Networking and HTTP

- `std.net`: retain opaque `Port`, `IpAddress`, `Endpoint`, `TcpConnection`,
  `TcpListener`, `UdpSocket`, and `Datagram`; open `PortError(..)` and
  `NetError(..)`; all validated accessors/constructors; scoped TCP/listener/UDP
  owners; bounded send/receive operations; and demand-driven streams. No raw
  `Socket` is exported here.
- `std.tls`: retain open verified `TlsTrust(..)`, opaque `TlsOptions` and
  `TlsConnection`, their transformations/accessors, `TlsError(..)`, scoped
  connection owners, bounded byte operations, and `tlsBytes`. Open trust is a
  closed safe policy choice; there is no insecure constructor.
- `std.http`: retain opaque `Url`, `Header`, `Status`, `Response`, and
  `HttpOptions`; open `Method(..)`, `HttpError(..)`, `RedirectPolicy(..)`, and
  `ReplayPolicy(..)`; pure validators/accessors; immutable request/body/policy
  transformations and getters; familiar URL-only verbs plus `*With` variants;
  dynamic, upload-stream, and scoped-response forms; status/header/body helpers;
  and bounded-body chunk/fold helpers. The broad surface represents genuinely
  different HTTP verbs, body ownership, and response storage modes over one
  maintained transport—not separate client implementations.

## Ordered V4 findings

1. Completed: closed `JsonNumber`/`JsonLimits` and migrated tests/docs.
2. Completed: migrated whole-file code to typed `std.fs` and reduced `std.io`
   to low-level handles.
3. Completed: moved non-core host primitives and raw host resource types into
   package-private `std.prim`.
4. Completed: made the six sentinel-oriented byte scanners package-internal.
5. Completed: re-ran the export inventory after every slice; no compatibility
   name remains beside the final API.

Documentation work proceeds alongside these migrations. Tutorial examples must
compile or run hermetically, and prose must distinguish concurrency from
parallelism, scheduling from result ordering, TCP/TLS from application framing,
HTTP responses from transport failures, and safe defaults from advanced policy.
