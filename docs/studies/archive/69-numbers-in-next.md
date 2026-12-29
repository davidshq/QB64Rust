# 69. How numbers work in the edition `next`

**Status:** answered (user, 2026-12-18) and built (OpenSpec change `next-numbers`). Written by Claude. The user decided the five
rules of §4 and the one on colors (`DECISIONS.md` 2026-12-18).

**Question:** how should numbers work in `next`, so that no answer is silently wrong, and a beginner need not know
how many bits a type has?

**Answer:** five rules (§4). Whole numbers compute in 64 bits, and one that does not fit raises error 6. Fractions
compute in `DOUBLE`, but `SINGLE` with `SINGLE` stays `SINGLE`. A written number takes the type of what it stands
beside. A fraction goes into a whole-number type only when the program says how. Bits are for whole numbers. In the
loops measured, the checks cost between nothing and about a quarter (§5).

It answers questions Q3, Q4, Q5, Q10, Q11, Q17, Q18 and Q28 of `studies\67` §7, and what is left of Q7 and Q9.

## 1. What goes wrong today

Each line was run in `next` on 2026-12-18, with a declaration for each variable.

| Program | Prints | Right | Question |
|---|---|---|---|
| `days = 30` (`INTEGER`): `PRINT days * 24 * 60 * 60 * 1000` | -1702967296 | 2592000000 | Q10 |
| `n = 100000` (`LONG`): `PRINT n * n` | 1410065408 | 10000000000 | Q5, Q10 |
| 14! in a `LONG` | 1278945280 | 87178291200, or an error | Q10 |
| `n = -2` (`LONG`), `u = 1` (`_UNSIGNED LONG`): `PRINT n < u` | 0, false | -1, true | new |
| The same: `PRINT n + u` | 4294967295 | -1 | new |
| `PRINT 16777217 + 0!` | 1.677722E+07 | 16777217 | Q3 |
| `q = 9007199254740993` (`_INTEGER64`): `PRINT q * 1.0` | 9.007199E+15 | 9007199254740992, the nearest `DOUBLE` | Q3 |
| `i = 2` (`INTEGER`): `PRINT i ^ .5; (i + 0) ^ .5` | 1.414214 1.414213562373095 | One of them, twice | Q5 |
| `PRINT &HFFFF = 65535` | 0, false | -1, true | Q28 |
| `avg = 7 / 2` (`LONG`) | 4 | 3.5, or an error | Q11 |
| `d = .4`: `IF d THEN`, and `IF d OR 0 THEN` | true, and false | The same twice | Q18 |
| `d = 2.5000001` into an `INTEGER`, and into a `LONG` | 2, and 3 | 3 twice | Q17 |

QuickBASIC 4.5 does better on several of these (run on 2026-12-18). `300 * 300` with an `INTEGER`, and
`2000000000 + 2000000000` with a `LONG`, raise error 6. 16777217 in a `LONG` plus a `SINGLE` of 0 is 16777217.
2.5000001 goes into an `INTEGER` as 3.

## 2. What is decided

All by the user.

- No silent conversions between types: "Avoid" (2026-12-04, `..\language-history\LESSONS.md`).
- Simplicity over efficiency: "Adopt" (2026-11-11, the same file).
- A declaration names its type, so `SINGLE` is never a default (Q14, 2026-12-18).
- A `FOR` with an integer counter refuses a step that is or could be a fraction, in a message that names `\` (Q25,
  2026-12-18).
- `/` by 0 raises error 11, and a fraction too large for the integer type it goes into raises error 6 (Q7 and Q8,
  2026-12-18).
- `SELECT CASE` compares as `=`, `<` and `>` do (Q23, 2026-12-18).
- All five rules of §4, as proposed, with the compile error in rule 4 (2026-12-18).

## 3. What other languages do

Python 3.15, Go, Rust, JavaScript, F# and Visual Basic .NET were run on 2026-12-18, and QuickBASIC 4.5 too. For
Clojure, Elixir, Swift and FreeBASIC, and for more on overflow, see the table of `studies\67` §7.

| | Go | Python | Others |
|---|---|---|---|
| Whole numbers too large (Q10) | Wrap | No limit | Error: QuickBASIC 4.5, Visual Basic .NET. Rust: an error in a debug build |
| A fraction into a whole number (Q11) | Compile error | Error as an index and in `range` | Compile error: Rust, F#, and Visual Basic .NET with `Option Strict`. Rounds: Visual Basic .NET without it, QuickBASIC 4.5. Cuts off: JavaScript's `Int16Array` |
| `.4 OR 0` (Q18) | Compile error | Error | Rounds: Visual Basic .NET, QuickBASIC 4.5. Cuts off: JavaScript |
| A number as a condition (Q18) | Compile error | Allowed; .4 is true | Compile error: Rust. Allowed: the BASICs, JavaScript |
| `0xFFFF`, or `&HFFFF` (Q28) | 65535; a compile error in an `int16` | 65535 | 65535: Visual Basic .NET, F#, JavaScript; Rust as Go. -1: QuickBASIC 4.5 |
| A 32-bit .1 equal to .1 (Q4) | Yes: the .1 takes the 32-bit type | No such type | No: Visual Basic .NET |
| .1 + .2 equal to .3, in 64 bits (Q4) | Not run with variables | No | |

Two patterns stand out:

- **The languages that wrap mostly refuse to mix types.** Go and F# do, and so does Rust, whose optimized build wraps. C#
  wraps and mixes (`studies\67` §7). We mix types *and* wrap, so more sums go wrong unseen.
- **The newer languages refuse a fraction where a whole number belongs.** The older BASICs round it.

## 4. The rules

### Rule 1. Whole numbers compute in 64 bits, and never wrap (Q5, Q9, Q10)

- `+`, `-`, `*`, `\` and `MOD` on whole numbers of any types compute in `_INTEGER64`. A result that does not fit
  raises error 6. So does a value that does not fit the variable it is stored in.
- The small types (`_BYTE`, `INTEGER`, `LONG`) are ways to store a number, not to compute.
- With an `_UNSIGNED _INTEGER64` operand, the result is the true one if `_UNSIGNED _INTEGER64` holds it, and error 6
  if not.
- Whole numbers compare by value, whatever their types. -2 is less than 1.
- A `CONST` follows the same rules, and its error is a compile error.
- A 32-bit color, such as `_RGB32(255, 0, 0)`, does not fit in a `LONG`. Storing one there is a compile error that says
  `AS _UNSIGNED LONG`.

```basic
PRINT days * 24 * 60 * 60 * 1000    ' 2592000000
n = n * n                           ' error 6, if n is a LONG and the result does not fit
```

**A program that wants wrapping** masks the bits, as a Python program does:

```basic
h = (k * 16777619) AND &HFFFFFFFF   ' a 32-bit hash, with h an _UNSIGNED LONG and k an _INTEGER64
```

This needs no new word while the product fits in 64 bits, as it does for the usual 32-bit hashes and random number
generators. A 64-bit hash needs a form of its own, such as a function that multiplies and wraps. That can wait until
a program wants it.

### Rule 2. Fractions compute in `DOUBLE`, and two `SINGLE`s in `SINGLE` (Q3, Q5)

| Operands | Computes in, and gives |
|---|---|
| `SINGLE` with `SINGLE` | `SINGLE` |
| `_FLOAT` with anything | `_FLOAT` |
| Any other pair with a fraction | `DOUBLE` |
| `/` and `^` on whole numbers | `DOUBLE` |

`studies\67` advised `DOUBLE` for everything, with `SINGLE` as storage only. Two things found here speak against it:

- **The digits.** With `price` a `SINGLE` of 19.99, `price * 3` prints 59.97. Computed in `DOUBLE` it prints
  59.97000122070312, since 19.99 is only nearly so in a `SINGLE`. A beginner would take that for a bug.
- **The speed.** A loop on a `SINGLE` takes about 1.4 times as long in `DOUBLE` (§5).

A whole-number variable with a `SINGLE` gives `DOUBLE`, so 16777217 plus a `SINGLE` of 0 stays 16777217. The cost is
that `price * n` shows the long digits. The cure is to declare prices `AS DOUBLE`, and the tutorial should do so.

### Rule 3. A written number takes the type of what it stands beside (Q3, Q4, Q28)

- Beside a `SINGLE`, 2.1 is a `SINGLE`. So `s = 2.1` is true after `s = 2.1`, and `price * 3` is a `SINGLE`. A whole
  number that a `SINGLE` cannot hold, such as 16777217, makes the operation `DOUBLE`.
- Anywhere else, a written number with a fraction is a `DOUBLE`.
- Two variables compare in the wider type. A `DOUBLE` holding 2.10000001 is then not equal to 2.1, as it is today.
- `&HFFFF` is 65535. A written number that does not fit where it is stored is a compile error: `i = &HFFFF` with `i`
  an `INTEGER`. This is Go's and Rust's rule.

**The trap that stays:** with `x` at .1 and `y` at .2, `x + y` prints .3, and `x + y = .3` becomes false. It is false in
Python, whose `print` shows why: 0.30000000000000004. Today ours is true, since it compares in `SINGLE`. A lint on `=`
and `<>` between fractions should say so, and suggest `ABS(a - b) < .000001`.

### Rule 4. A fraction goes into a whole number only when the program says how (Q11, Q17)

- `avg = sum / n`, with `avg` a `LONG`, is a compile error. The message shows the ways out: "`avg` holds whole numbers
  and this may be a fraction: declare it `AS DOUBLE`, divide with `\`, or write `CLNG(…)`, `INT(…)` or `FIX(…)`".
- It holds wherever a whole number is needed: a store, an argument, an array's index, the operands of `\` and `MOD`.
- `INT` and `FIX` give a whole number, where today they give the type of their argument. So `INT(RND * 6) + 1` stays as
  it is. A value that `_INTEGER64` does not hold raises error 6.
- A written number that is whole, such as `1E3`, is allowed.
- `CINT`, `CLNG` and the rest round the value once, so 2.5000001 is 3 in every type.

`studies\67` advised a lint. The rulings since then point to an error: Q25 made the same mistake an error in a `FOR`, and
the verdict of 2026-12-04 avoids silent conversions. **The cost is real:** `n = VAL(s)` and `n = TIMER` become errors, and
both are common in BASIC. They read `n = CLNG(VAL(s))`, or go into a `DOUBLE`.

### Rule 5. Bits are for whole numbers, and no result is infinite (Q18, Q7)

- `AND`, `OR`, `XOR`, `NOT`, `EQV` and `IMP` with a fraction are compile errors. The message says to compare:
  `IF d <> 0 OR …`.
- `IF d THEN` stays, and is true for any number but 0.
- A fraction that grows too large raises error 6 where the value is stored, printed, compared or passed, in place of
  infinity.

Not solved by this: `IF NOT n THEN` with `n` at 1 is true, and `IF 1 AND 2 THEN` is false, since both work on bits. A true
type for true and false would solve it, and is a question of its own.

## 5. What it costs in speed

Measured on 2026-12-18 with small C++ programs in the shape of the code that QB64Rust generates, the checks of array
indexes included. Built with the bundled clang at `-O2`; the best of 25 runs, and three rounds of that. The numbers are
the time relative to today. They are from one Windows machine in use, and rounds differ by up to about 10%.

| Loop | Today | Rule 1 | 32 bits with checks, for comparison |
|---|---|---|---|
| A running sum | 1 | 1.08 to 1.13 | 0.37 to 0.39 |
| Filling an array | 1 | 1.07 to 1.12 | 1.15 to 1.18 |
| Multiplying matrices | 1 | 1.10 to 1.12 | 1.20 to 1.25 |
| Recursive calls (Fibonacci) | 1 | 1.22 to 1.26 | 1.04 to 1.14 |

| Operation | Relative to today |
|---|---|
| `/` in `DOUBLE`, with the check for 0 (today it computes in `long double`) | 0.82 to 0.93 |
| The same, with the check for infinity | 0.93 to 1.04 |
| `*` and `+` on a `DOUBLE`, with the check for infinity | 1.05 to 1.14 |
| `*` and `+` on a `SINGLE`, computed in `DOUBLE` | 1.40 to 1.47 |
| A `DOUBLE` into a `LONG`, with the check | 0.99 to 1.04; 0.79 to 0.85 with the processor's newer rounding instruction |

- **64 bits with checks costs about as much as 32 bits with checks.** So the wider arithmetic, which gives the right
  answer more often, is nearly free once there are checks.
- The running sum of 0.37 is not explained, and is no reason for 32 bits.
- The checks of `/` and of the store into a `LONG`, decided on 2026-12-18, cost nothing that shows.

**In real programs, and on wasm.** Measured on 2026-12-28 with a prototype of the compiler, on BASIC programs. Medians of five
rounds; 1 is today. A default build has no `-O2`:

| Loop | Native default | Native `-O2` | wasm default | wasm `-O2` |
|---|---|---|---|---|
| A running sum | 4.0 | 1.08 | 6.9 | 1.7 |
| Filling an array | 1.6 | 0.9 | 2.3 | 1.3 |
| Multiplying matrices | 1.8 | 1.1 | 2.0 | 1.4 |
| Recursive calls (Fibonacci) | 1.04 | 1.0 | 1.15 | 0.8 |

Civil War Strategy, played by the computer on both sides in the default build, takes 1.02 times as long native and 1.09 on
wasm. It never relied on wrapping. Its C++ grows by 5%. More: `design.md` of the OpenSpec change `next-numbers`, Context.

## 6. The panel's view

- *Teacher of beginners:* rules 1 and 3 first. The milliseconds of 30 days must not be negative. Rule 4 will be met on
  the first day, at `avg = sum / n`. Its message matters more than the rule.
- *Compiler and languages engineer:* all five, as one change. Each removes a case from `expr.type.2` to
  `expr.type.9`: today's table of computing types and reported types becomes the table of rule 2.
- *QB64 engineer:* **colors are the hard case.** `_RGB32(255, 0, 0)` is 4294901760, and much QB64 code keeps it in a `LONG`,
  where it wraps to -65536. Under rule 1 that raises error 6. `_UNSIGNED LONG` is the right type, and the compiler can
  say so when it sees the store: one unsigned type into a smaller signed one.
- *Test engineer:* the conformance programs for numbers can be written from §4 directly. A generator can compare
  with Python, whose whole numbers have no limit.
- *Rust engineer:* the checks belong in one place, the store and the operator, not in each caller.
- *Game programmer* (added, since games are what most QB64 programs are): the cost of rule 1 is fine. Rule 2 as written
  keeps `SINGLE` fast, which matters for positions and speeds in large arrays.
- *Pragmatic engineer:* rule 4 is the one that may annoy. Build it, port a game's calculations, and look again once it has been used.

## 7. What comes next

An OpenSpec change, since the rules touch the checker, the generator, libqb's `INT` and `FIX` and the
wasm target together. Its first step is the measurement on a game and on wasm.
