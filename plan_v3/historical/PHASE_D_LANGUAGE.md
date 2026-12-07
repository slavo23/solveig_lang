# Phase D — Language surface: numerics, strings, user-defined operators, monadic IO

This phase changes language behavior deliberately. Every task updates goldens
and adds new golden cases. Surface breakage is allowed (locked decision #9)
but each break must update prelude + examples + goldens in the same task.

Theory: THEORY.md §Fixity, §Overloading, §IO. Haskell 2010 Report §4.4.2
(fixity), §10.6/GHC for the resolution algorithm; Wadler–Blott for
class-based operator overloading; typechecker-zoo type-classes for Num/Eq
shape.

## Tasks

### D1 Builtins mechanism (runtime prerequisite for everything below)
- `BuiltinId(u16)` + a registry in `solveig-vm`:
  `Builtin { id, name: &'static str, arity, run: fn(&mut VmCtx, &[Value]) ->
  Result<Value, RuntimeError> }`. New IR/CC node `CallBuiltin(BuiltinId,
  args)`; new instruction `CallBuiltin { id, arg_count }`. Builtins must be
  first-class-able: when referenced unapplied, wrap in a compiler-generated
  eta-expanded function (lowering does this; the VM never sees a bare
  builtin value).
- The compiler exposes builtins to the language via a compiler-owned
  `prelude.prim` module whose defs are `DefId → BuiltinId` bindings with
  declared schemes (a table in the driver, not a .sv file).
- Tests: a builtin `primAddInt` wired end-to-end replacing nothing yet
  (temporary probe test, removed in D3).

### D2 Literals: Float, Char, String
- Lexer: float literals (decimal + exponent; a token that requires a digit
  after `.` to avoid clashing with module dots), char literals `'a'` with
  escapes `\n \t \\ \' \" \u{...}`, string literals `"..."` with the same
  escapes. Negative literals remain unary-minus applications.
- `Literal::{Int(i64), Float(f64), Char(char), Str(StrLitId)}` — string
  literal payloads live in a per-program constant pool (`Vec<String>` built
  in lowering; the checker just carries an interned Symbol or index; do NOT
  put user strings in the identifier interner's semantic paths — same
  interner storage is fine, but document).
- Checker: literal typing — for now **monomorphic defaults**: Int lit : Int,
  Float lit : Float (no Num-polymorphic literals; note as future work in
  DECISIONS.md), Char : Char, Str : String.
- VM: `Value::Float(f64)` (Value stays Copy; note: Eq on f64 — implement
  PartialEq manually or store bits; decide+record). Heap object
  `Str { bytes: ByteRef }` backed by a new byte arena in PayloadStore style;
  string constants loaded via a `PushStr(u32)` instruction from the program
  constant pool.
- Exhaustiveness: Float/Char/String literals in patterns — Char patterns
  allowed (open type, requires wildcard), Float patterns REJECTED with a
  diagnostic (new code), String patterns allowed (open).
- Golden cases: `smoke_float`, `smoke_string_char` (arith, comparisons via
  builtins from D3, concatenation, escapes printed).

### D3 Primitive operations as builtins
- Register: Int arith/compare; Float arith/compare; `intToFloat`,
  `floatToInt` (truncation; document), `intToString`, `floatToString`,
  `charToString`, `stringLength`, `stringAppend`, `stringSlice`,
  `stringCharAt` (returns `Maybe Char` — needs prelude Maybe), `stringEq`,
  `stringCompare`, `charEq`, `charCompare`, `stringToChars`/`charsToString`
  ([Char] bridge). Semantics decisions to implement AND document in code:
  Int division/mod by zero → RuntimeError (trap, tested); Int overflow →
  wrapping (i64 wrapping_*, documented); Float per IEEE-754.
- `BinOp`/`UnOp` in the checker keep working this phase (they die in D5).

### D4 Fixity declarations + operator definitions (parser + resolver)
- Surface syntax: `infixl 6 +;`, `infixr 5 ++;`, `infix 4 ==;` fixity decls;
  operator identifiers = maximal munch over symbol chars
  `! # $ % & * + . / < = > ? @ \ ^ | - ~ :` excluding reserved (`= : :: ->
  => | \\` etc. — enumerate reserved exactly, mirroring Haskell 2010 §2.4);
  definitions `(<+>) x y = ...` and signatures `(<+>) : ...`; parenthesized
  operator as expression `(<+>)`; backtick-infix is NOT included (record).
  Operators starting with `:` reserved for future constructor operators —
  reject with diagnostic.
- Parser: parse operator expressions as a FLAT sequence
  `OpSeq(operand (op operand)*)` — do not build the tree in the parser.
- Fixity resolution pass (in solveig-syntax, run by resolve after names are
  known, since fixity of an imported operator comes from its defining
  module's API): the standard precedence-climbing reorder per Haskell 2010
  §10.6, with errors for: mixing same-precedence infixl+infixr
  (missing-parens diagnostic), unknown operator, double unary minus issues.
  Default fixity for undeclared operators: `infixl 9`. Unary minus keeps
  special precedence 6 handling per Haskell.
- ModuleApi exports fixities alongside terms. Cons `::` becomes a real
  operator? NO — keep `::` as builtin list-cons syntax for now (it doubles
  as pattern syntax; record decision; can revisit).
- Unit tests: table of expressions → resolved tree shapes, incl. `a - b - c`
  left assoc, `a ^ b ^ c` right assoc if declared, mixed-fixity error case.

### D5 Operators become prelude class methods; kill hardcoded BinOp typing
- Prelude gains (compiler-checked like any module):
  `class Eq a where (==) : a -> a -> Bool; (/=) ...` (default `/=` if C6
  landed; else define `/=` as a function),
  `class Eq a => Ord a where compare : a -> a -> Ordering; (<) (<=) (>) (>=)`
  (methods or derived functions — methods, matching Haskell),
  `class Num a where (+) (-) (*) : a -> a -> a; negate : a -> a`,
  `class Num a => Fractional/Integral`? — NO, keep it minimal: `div`, `mod`
  as Int-only prelude functions; `(/)` as a `Num`-adjacent
  `class Fractional a where (/) : a -> a -> a` with only the Float instance.
  Instances: Eq/Ord/Num for Int and Float (bodies call D3 builtins),
  Eq/Ord for Char, String, Bool, Unit?, List, Maybe, Pair (structural,
  written in Solveig).
- Checker: DELETE `solve_binary_operator_inference` /
  `solve_unary_operator_inference` and the `BinaryOperator`/`UnaryOperator`
  AST nodes end-to-end (surface parses `+` as an ordinary operator var; the
  old `SurfaceBinOp` path dies). `-` unary → `negate`. Lowering/VM keep
  `Binary/Unary` instrs ONLY as the implementation of the D3 builtins
  (builtin bodies use them), or fold into builtin fns — implementer's choice,
  recorded.
- Performance note (record in DECISIONS.md, do not act): Int arithmetic now
  goes through dictionaries; a later specialization/inlining pass is future
  work. Do not "optimize" by special-casing in the checker.
- This is the riskiest task for goldens: every example using `== < +` now
  elaborates through Eq/Ord/Num. Update prelude typeclasses.sv to the new
  operator classes (the old `eq` function becomes `(==)`; keep `eq` as an
  alias temporarily if it shrinks the diff, then remove). All goldens
  re-verified; outputs must be identical values.

### D6 Monadic IO
- `IO` TyConId exists since B3. Builtins: `pureIO : ∀a. a -> IO a`,
  `bindIO : ∀a b. IO a -> (a -> IO b) -> IO b`, `printLine : String -> IO
  Unit`, `printStr`, `readLine : IO String`, `getArgs : IO (List String)`.
- Runtime representation: `IO a` value = a nullary-ish closure/thunk that
  the runtime *performs*: represent as an ordinary closure of one Unit
  argument (`IO a` ≈ `Unit -> a` operationally); `pureIO x` = closure
  returning x; `bindIO m f` = closure that runs m, applies f, runs result;
  `printLine s` = closure that writes via VmCtx (VmCtx gets a
  `stdout: &mut dyn Write` so tests capture output — thread through
  `run_project_capture`). Implement bind/pure as builtins constructing
  closures (needs a small closure-construction hook in the builtin ctx, or
  implement bind/pure in Solveig over a single `unsafePerform`-style prim —
  choose the design that avoids exposing unsafety to users: recommended is
  compiler-generated CC-level functions for pure/bind, builtins only for the
  real effects).
- Driver: if `main : IO τ`, evaluate then PERFORM it; print nothing extra
  (programs now print explicitly). If `main` is non-IO, keep today's
  behavior (evaluate and display) — the REPL-ish mode. Checker enforces
  nothing about main's type beyond existence (record).
- Prelude: `mapM_`, `forM_`? — just `mapIO_ : ∀a. (a -> IO Unit) -> List a
  -> IO Unit` and `seqIO` minimal set, written in Solveig.
- Golden cases: hello-world; echo (feed stdin in harness — VmCtx gets
  `stdin: &mut dyn BufRead`); a program printing computed results (port one
  existing example, e.g. nqueens, to IO-printing as a new case; keep the old
  value-mode case too).
- `do`-notation: NOT in this phase (backlog; record).

### D7 Show and principled display
- `class Show a where show : a -> String` with instances for primitives
  (via builtins `intToString` etc.) and structural instances for
  List/Maybe/Pair/Bool/Ordering written in Solveig.
- Value-mode `main` display: driver uses `show` when a `Show` instance for
  main's type is solvable (solve at compile time, wrap main), else falls
  back to the structural VM display. Delete `display.rs` name/shape sniffing
  (`try_nat` heuristic dies; goldens for value-mode cases updated
  deliberately — this WILL change some outputs; the new outputs are the
  contract now).

### D8 Diagnostics + docs sweep
- New diag codes documented in a `docs/diagnostics.md` index (one line
  each). README updated: type/operator/IO features, new pipeline. Golden
  diag cases for: unknown operator, fixity conflict, float pattern, missing
  Show in value mode? (fallback exists, so no), no-instance for `+` on
  String (nice error mentioning Num).

## Exit criteria
- All D golden cases green; entire old suite green (with deliberate,
  reviewed updates from D5/D7 only).
- No `SurfaceBinOp`/hardcoded operator typing remains.
- IO programs run under the harness with captured stdin/stdout.
- Core linter green throughout.
