# Design: next-numbers

## Context

Why, and what a program sees: `proposal.md` and the specs. The rules themselves, with other languages beside them:
`studies\69`.

**Whose decisions these are.** The user ruled the 14 questions on 2026-12-18 and confirmed them on 2026-12-27
(`DECISIONS.md`). What the rulings do not name is Claude's choice, listed in D10.

How the code works today:

- **Two types for each value.** `Expr` (`crates\sema`) has `ty`, the type its C++ is held in, and `qb`, the type QB64pe
  believes it has. `op_typing` in `check\ops.rs` gives both for every operator. That is why `i ^ .5` and
  `(i + 0) ^ .5` print differently.
- **One way into a typed place.** `Checker::store` (`check\expr.rs`) converts a value for a variable, an argument and an
  index. `slot_arg` (`check\builtins.rs`) uses it for the built-ins, and `for_header` (`check\blocks.rs`) for a `FOR`.
- **Constants are folded** when `Settings::fold` is on. `QB64RUST_NO_FOLD` turns it off for tests.
- **A failing statement stores nothing.** The generator tests for a pending error before a store only where
  `Facts::may_raise` (`crates\ir`) says that the value can fail. Today `a + b` cannot. After this change it can, so many
  more stores get the test.

Measured on 2026-12-28, beside the study's findings:

| Fact | What it means here |
|---|---|
| **A build has no `-O2` unless `OptimizeCppProgram` is on**, and it is off by default | The study measured at `-O2` only. A default build pays more |
| `PSET` and `COLOR` take their color in a `LONG` slot | With an exact store, `PSET (x, y), _RGB32(255, 0, 0)` would raise error 6 (D6) |
| `_MOUSEX` and `POINT` report `DOUBLE` | `x = _MOUSEX` would be a compile error (D6) |
| `_PRINTSTRING`, `PSET`, `CIRCLE` and `_PUTIMAGE` take positions as fractions | Centering a picture with `/` stays allowed. `LOCATE` takes whole numbers |
| `long double` is 16 bytes in software on wasm | `/` on whole numbers gets faster there: `DOUBLE` with the check takes .03 of the time without `-O2` |
| `HEX$(k - 4)` with `k` at 3 prints nothing | One type for each value ends this fault |

**The cost, measured with the prototype of D1** on 2026-12-28. Medians of five rounds; 1 is today:

| Loop | Native default | Native `-O2` | wasm default | wasm `-O2` |
|---|---|---|---|---|
| A running sum | 4.0 | 1.08 | 6.9 | 1.7 |
| Filling an array | 1.6 | 0.9 | 2.3 | 1.3 |
| Multiplying matrices | 1.8 | 1.1 | 2.0 | 1.4 |
| Recursive calls (Fibonacci) | 1.04 | 1.0 | 1.15 | 0.8 |

- **The running sum in the default build is over the limits of D1**, 2 native and 3 on wasm. Every other number is under
  them. The spread is 1% to 25% in the default build and 1% to 10% with `-O2`.
- **`always_inline` does not bring it under them**: 3.1 native and 6.8 on wasm.
- **Civil War Strategy**, in the default build with `always_inline`, takes 1.02 times as long native (spread 2%) and 1.09 on
  wasm (spread 11%). All games ended as they do today.
- **No check failed in the nine native games**, so the game does not rely on wrapping there.
- **Size:** the game's C++ grows by 5%. Its program grows by 2% native and 3% on wasm, with `always_inline` by 4% and 6%.
- The prototype keeps today's types for fractions, so `/` still computes in `long double`.

**The lines that the rules refuse**, counted on the same day. All are fractions for whole numbers. No written number and no
color was refused.

| Program | Places |
|---|---|
| Civil War Strategy | 190, such as `small_army_strength# * attack_strength` and `POINT(2) - 10` |
| The guide | 11 lines in 6 files: `(c - 1) * TILE + TILE / 2` and its twin for the row in the gem-hunt files, and `VAL(answer)` in `read-a-number.bas` |

## Goals / Non-Goals

**Goals:**

- No whole number is silently wrong, and no fraction is lost without a word in the source.
- One place in the checker types the operators of `next`, and one place converts a value for its target.
- The edition `qb64pe` keeps its C++ to the byte, apart from the corrected line of the module `Text` (D2).
- A program gives the same result with and without constant folding.

**Non-Goals:**

- `READ` and `INPUT` of a fraction into a whole-number variable: they round, as today. The value comes from data, so no
  compile error can say it.
- A `FOR` with a fraction as its counter keeps its arithmetic.
- `$CHECKING:OFF` does not take the checks of numbers away. Its spec says that it changes no value.
- A type for true and false, a type for colors, and 64-bit arithmetic that wraps.

## Decisions

### D1. Measure first, with a prototype that is thrown away

A copy of the compiler in a scratch worktree writes the checks of D4 for every program, also of the edition `qb64pe`. In
the prototype a failed check counts itself and goes on with today's value, since the game may rely on wrapping. It treats
every operator as one that can fail, so the tests before stores are counted too.

- **The game** is Civil War Strategy, where `tests\autoplay.py` has the computer play both sides: seeds 1 to 3 in three rounds,
  one game at a time, native and on wasm, in the default build. That is about 10 minutes (user, 2026-12-28, *instead of* ten
  seeds and five rounds in both builds, about 3 hours). It shows whether a real program feels the cost. A result too close
  to a limit to call is given with its spread, and no more games are run.
- **Loops:** the study's four, as BASIC programs, native and on wasm.
  Five rounds each, with the default build and with `-O2`.
- Also the size of the C++ and of the program.
- **Rounds:** the old and the new compiler in turn, on a machine with no other heavy work. The medians are compared, and
  each is given with its spread, from the fastest round to the slowest.

**The limits are Claude's.** Work stops, and the user gets the numbers and decides, when one of these is passed in either
build:

| | Native | wasm |
|---|---|---|
| The game's time, against today | 1.10 | 1.25 |
| Any of the four loops, against today | 2 | 3 |
| The size of the game's program, against today | 1.15 | 1.15 |

The loops have a limit of their own because a game that spends its time on text and pictures can hide what arithmetic costs.

**The prototype also counts the errors to come.** For the guide's programs and for the game it lists each line that D5
would refuse, each written number that does not fit (D3) and each color in a `LONG`, and compiles on. The user sees the
counts, with a few of the lines, before group 2 starts.

If only the default build is above a limit, the first remedy is to mark the helpers `always_inline`. The next is to build
programs of `next` with `-O1`, which would be a question for the user.

*Instead of* measuring after building: the ruling says that rule 1 is looked at again if wasm is much slower.

### D2. One table for the operators of `next`

A new module `crates\sema\src\check\numbers.rs` holds `next_typing`, beside `op_typing`, which stays as it is.
`Checker::prefix` and `binary_of` take it where the new `Checker::next_numbers(span)` holds: `Settings::next_forms`, and not in
QB64pe's own files. It gives `ty` and `qb` the same type. A built-in whose C++ result has another type than the language
says gets a conversion around it (D6), so that no value of `next` has two types.

The rules hold in the standard module `Text` too, whose file is ours and not QB64pe's. Its `Bytes$` runs `u = v`, with `v` a
`LONG` that holds four packed bytes and is negative for every character of four bytes. The line becomes
`u = _CAST(_UNSIGNED LONG, v)`, which gives the same bits in both editions. *Instead of* leaving our modules out of the rules: a
program could then not tell which rules a module follows.

`fold_binary` folds in `next` only when the exact result fits. Any other operation is left to the run, where it raises its
error. So folding changes nothing.

*Instead of* cases for `next` inside `op_typing`: that function is QB64pe's rules, measured line by line.

### D3. Written numbers

The checker keeps a list of the written numbers by their place in the source, `Checker::marks`. `Checker::number` adds a number
without a type of its own, and so does the use of a constant without a type. Parentheses and a `-` keep the mark, and
everything else drops it, a folded operation too. The same list marks colors. *Instead of* a flag in `Expr`, which every
place that makes an `Expr` would have to set.

- `binary_of`, the comparisons of a `CASE`, `_IIF`, `_MIN`, `_MAX` and `_CLAMP` give a written operand the type of the other one.
- `store` gives it the type of its target. A whole one that does not fit is the compile error, with `literal::range`.
- `literal::number` gets the rules of `next` for `&H`, for a suffix that is too small and for the exponent letter `E`,
  which no longer says `SINGLE`.

### D4. The checks, in one header

`crates\codegen-cpp\src\num_rt.h` holds small inline functions: the sum, difference, product, quotient and remainder of two
whole numbers, the store into each narrower type, a fraction to a whole number, `/` with the test for 0, a test that a
fraction is finite, and the comparison of a signed with an unsigned 64-bit number. They use clang's
`__builtin_add_overflow` and its kin. A program gets the header only when it uses one. libqb does not change.

- In the IR, `Binary` gets `checked`, and `ConvKind` gets `Fit` (whole to whole), `FitColor` (a color's slot, D6), `RoundFit`, `FloorFit`, `CeilFit`, `ChopFit` (fraction to
  whole) and `Finite`. `Facts::may_raise` is true for each.
- Where the checker can see that a result fits, it leaves the check out. It works out the range of each operand from its type,
  its number or the operation that gave it (`Range` in `numbers.rs`), and compares the range of the result. So `a(i + 1)` costs
  one plain addition, and `b = n AND 255` one plain store. The width alone does not say it: the product of two
  `_UNSIGNED LONG`s may be beyond `_INTEGER64`.
- A failed check calls `error(6)` or `error(11)` and gives 0. The statement then stores nothing, as for any error
  (`try-catch`, design D6).

*Instead of* `-ftrapv`: it ends the program, where a `TRY` must take the error.

### D5. A fraction for a whole number

`store` refuses a floating-point value for an integer type where `next_numbers` holds, unless it is written and whole. The
message is made in one function in `numbers.rs`, from what the value is:

| The value | The message offers |
|---|---|
| `/` | `\`, and `CLNG`, `INT`, `FIX` |
| `VAL(s)` | `CLNG(…)`, which rounds, and `VAL(s, LONG)`, which drops the fraction: 2.7 gives 3 and 2 |
| `^` of whole numbers, as bits | `_SHL(1, n)` |
| Anything else | `CLNG`, `INT`, `FIX` |

For a variable as the target it says first to declare it `AS DOUBLE`. The operands of `\`, `MOD` and the bit operators go
through the same function.

### D6. The built-in functions and statements

- `result_types` (`crates\sema\src\builtins.rs`) gets a second answer for `next`. `INT`, `FIX`, `_CEIL` and `_ROUND` become
  conversions of D4, not calls. `POINT` with two arguments, `_MOUSEX`, `_MOUSEY` and `ERL` give `_INTEGER64`. Read in libqb on
  2026-12-28: each of these returns a whole number in a `double`. `_MOUSEWHEEL` and `POINT(2)` may give a fraction and stay `DOUBLE`.
- `ABS` of an `_UNSIGNED _INTEGER64` keeps that type, since `_INTEGER64` does not hold all its values.
- `_SHL` and `_SHR` give an `_INTEGER64` for a value of a signed type, a written number among them, and an
  `_UNSIGNED _INTEGER64` for one of an unsigned type. The 64 bits are the same as today. So `n * _SHL(1, 3)` with a negative
  `n` computes in `_INTEGER64`.
- `_SETBIT`, `_RESETBIT` and `_TOGGLEBIT` follow the same rule (user, 2026-12-28; built in group 4). They give an
  `_UNSIGNED _INTEGER64` today, so `n = _SETBIT(n, 3)` with a negative `n` would raise error 6.
- `slot_arg` has one exception: a slot that takes a color holds the values of `LONG` and of `_UNSIGNED LONG`, by a `Fit` of its
  own. The built-in table gives such a slot the type `LONG` or `_UNSIGNED LONG`, as it does a length or a handle. So a list in
  `crates\sema\src\builtins.rs` names the color slots, by C++ name and position, as `sub_paint`'s fill is named today. Every
  other slot of 32 bits holds its own type only: `LEFT$(s, 3000000000)` raises error 6 and does not become a negative length.
- **Built with the whole numbers** (group 2), since a store that checks its range needs them: the color slots, `_SHL` and `_SHR`,
  the types of the mathematical functions, `VAL`, `TIMER`, `_IIF`, `_MIN`, `_MAX` and `_CLAMP`. So are the types of the six bit operators,
  and `_ANDALSO`, `_ORELSE` and `_NEGATE` on fractions. Until group 3 a fraction for a whole number is rounded, and then
  checked.

### D7. FOR

`for_header` checks the first value and the step with D5. A loop with an integer counter counts in the counter's own type,
with the step an `_INTEGER64`.

The limit keeps its own type, a fraction or a whole number beyond the counter's type too, and each pass compares the two by
value: two whole numbers in a type that holds both, or with `num_cmp`, and a fraction in `DOUBLE`, or in `_FLOAT` for a 64-bit
counter. So no limit has to be rounded or cut to the counter's type.

`NEXT` adds with the IR operation `NextCount`, which says whether the counter's type holds the sum. When it does not, the loop ends
without a store. A step written as a number needs neither the test for 0 nor the one for its sign.

A loop with a floating-point counter counts as in the edition `qb64pe`, but with `NextCount` too: it ends without a store when
the sum is infinite in the counter's type.

### D8. Constants

In `next`, `constants_next.rs` checks the operators of a constant with the functions that check a statement's. They give the
same tree of operators and conversions, and the module computes it as the program would. A result that would raise an error is
a compile error. The functions are those of `consteval.rs`, with the type that each has in a statement. *Instead of* giving
`consteval::binary` the rules of `next` as a parameter: a second table of types could disagree with the first. An `&H`, `&O` or `&B` number of a `CONST`, of an enum's member and of
`STRING * n` is already read as in a statement (group 2): else a mask would have another value once it has a name. A test runs
each scenario's expression in a `CONST` and in a statement, and compares.

### D9. Tests

- **A generator against Python**, as the study's test engineer asked: `tools\numbers\make_numbers.py` writes programs with
  random whole numbers of every type under every operator, with the expected line from Python's unlimited integers.
  A fixed seed gives the same programs each time. It writes three programs of about 400 lines, which are kept with
  their expected output.
- **The scenarios** are CLI tests built in `next`, in `crates\driver\tests\it\numbers.rs`, with the longer programs in
  `numbers\`, as for `declarations.rs`. Compile errors are frontend snapshots.

### D10. Claude's choices, beside the rulings

| Choice | Why |
|---|---|
| A `FOR` whose counter reaches its type's largest value ends, and the counter keeps that value | `FOR b = 250 TO 255` is a correct loop. Error 6 at its end, as in QuickBASIC 4.5, would punish it |
| A color slot of a built-in takes `LONG` and `_UNSIGNED LONG` values, and no other slot does | Else no color could be passed to `PSET`. A length or a count must not wrap |
| `_SHL` and `_SHR` of a signed value give an `_INTEGER64` | The messages offer `_SHL(1, n)` for `2 ^ n`. With an unsigned result, `-5 * _SHL(1, 3)` would raise error 6 |
| `ABS` of an `_UNSIGNED _INTEGER64` keeps its type | Else a large one would raise error 6 |
| A counter of `_UNSIGNED _INTEGER64` counts in that type | `_INTEGER64` does not hold its upper half |
| `HEX$`, `OCT$` and `_BIN$` write a negative written number in 16 bits at least | `HEX$(-1)` stays `FFFF`, as today |
| `POINT(x, y)`, `_MOUSEX`, `_MOUSEY`, `ERL`, `_CEIL` and `_ROUND` give whole numbers | Their values are whole |
| `VAL`, `TIMER` and the mathematical functions give `DOUBLE`, not `_FLOAT` or `SINGLE` | Rule 2 names `DOUBLE` as the type for fractions |
| `NOT` of an unsigned number changes only its own bits | Else `u = NOT u` would raise error 6 |
| `AND`, `OR` and `XOR` of two unsigned numbers are unsigned | So that `NOT (a OR b)` fits again |
| `-u` of an `_UNSIGNED _INTEGER64` is an `_INTEGER64` | The rule for that type would make every such value error 6 |
| `_ANDALSO`, `_ORELSE` and `_NEGATE` take a fraction as `IF` does | Q18 names only the six words that work on bits |
| A constant without a type counts as a written number | `s = rate` is then true after `s = rate`. Go's untyped constants do so |
| A suffix that is too small for its number is an error | It is a written number that does not fit |
| An operation on two written numbers raises its error at run time | It would otherwise depend on constant folding |
| A step of 0 is an error for a fraction as the counter too | The loop would not end either |
| The lint on `=` warns only of a computed side | After rule 3, `s = 2.1` is right |

They get one row in `DECISIONS.md` (task 2.1).

## Risks / Trade-offs

- **The default build may be much slower in tight loops** (Context). → D1 stops the work and asks.
- **`2 ^ n` gives a `DOUBLE`, so `x AND 2 ^ n` and `n = 2 ^ 10` are compile errors.** Both are common in BASIC, and the study
  did not list them as a cost. They follow from the rulings Q5, Q11 and Q18. → The messages show `_SHL(1, n)` and `CLNG(…)`.
- **`LOCATE 5, (80 - LEN(t)) / 2` is an error too**, the usual way to center text. → The message names `\`.
- **`_SHL` of an unsigned value gives an `_UNSIGNED _INTEGER64`, so `n - _SHL(u, 3)` raises error 6 when the result is below
  0.** That is the ruling for that type. → The page of `_SHL` says so. A signed value gives an `_INTEGER64` (D6).
- **`n AND &HFFFF0000` of a negative `LONG` no longer fits a `LONG`.** → Its error 6 is right by rule 1. The page of `AND` shows
  `_UNSIGNED LONG` for masks.
- **The pragmatic engineer of the study expected rule 4 to annoy.** → The prototype counts the lines it refuses in the
  guide's programs and in the game, and the user sees the count before the rule is built (D1). Task 3.5 lists the edits made.
- **The change is large.** → Groups 2 to 5 each leave a working compiler, with the guide's programs that their rules break
  corrected.

## Open Questions

None. The choices of D10 are the user's to change before the change is applied.
