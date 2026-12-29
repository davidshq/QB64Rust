# Proposal: next-numbers

## Why

In the edition `next`, a sum can be silently wrong. `PRINT days * 24 * 60 * 60 * 1000` prints -1702967296 for 30 days.
`avg = 7 / 2` stores 4 in a `LONG`. -2 is not less than an `_UNSIGNED LONG` 1. To avoid this, a beginner has to know how
many bits each type has, and which type each operator computes in.

The user ruled on 14 questions about numbers on 2026-12-18, and on 2026-12-27 confirmed that they are to be built
(`studies\69` §4, `studies\67` §7). They are one change because each rule needs the others: whole numbers without
wrapping need the checked store, and the checked store needs to know which values may be fractions.

## What Changes

**First, the cost is measured** on a game, on loops and on the wasm target, as the user asked. Work stops there and the
user decides if it is above the limits in `design.md` D1. The same step counts the lines that the rule on fractions makes
errors in the guide's programs and in the game, so that the user sees the number before the rule is built.

Then the rules. All of it holds in the edition `next` only. **BREAKING** there.

- **Whole numbers compute in 64 bits and never wrap** (Q5, Q9, Q10). A result, or a stored value, that does not fit
  raises error 6. Whole numbers compare by value.

  ```basic
  PRINT days * 24 * 60 * 60 * 1000       ' 2592000000
  n = n * n                              ' error 6 when the result does not fit n
  ```

- **Fractions compute in `DOUBLE`, and `SINGLE` with `SINGLE` in `SINGLE`** (Q3, Q5). Every value has one type.
- **A written number takes the type of what it stands beside** (Q3, Q4, Q28). `s = 2.1` is true after `s = 2.1`.
  `&HFFFF` is 65535. A written number that does not fit where it is stored is a compile error, and so is a 32-bit color
  stored in a `LONG`.
- **A fraction goes into a whole number only when the program says how** (Q11, Q17). It holds for an index and an
  argument too.

  ```basic
  avg = sum / n                          ' a compile error for a LONG avg
  avg = CLNG(sum / n)                    ' rounds. sum \ n, INT(…) and FIX(…) are the other ways
  LOCATE 5, (80 - LEN(t)) / 2            ' a compile error too: write \
  ```

- **`AND`, `OR`, `XOR`, `NOT`, `EQV` and `IMP` take whole numbers only** (Q18). `IF d THEN` stays.
- **`/` by 0 raises error 11, and a fraction that grows too large raises error 6** (Q7, Q8).
- **A `FOR` with a whole-number counter** takes no step that may be a fraction, and does not round its limit:
  `FOR i = 1 TO 7 / 2` stops at 3. A step of 0 raises error 5 (Q25).
- **`2 ^ 3 ^ 2` is 64 in a `CONST` too** (Q9), and a lint asks for parentheses.
- **`PRINT +5` is allowed**, and `+` or `-` before a string is an error (Q1, Q2).
- A second lint warns of `=` and `<>` on a computed fraction, such as `x + y = .3`.

Not in this change: a type for true and false, a type for colors, a word for 64-bit arithmetic that wraps, and what
`READ` and `INPUT` do with a fraction for a whole-number variable (they round it, as today).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language/numeric-semantics`: written numbers, operators, checks, stores and bits in `next`.
- `language/builtin-functions`: what the built-in functions take and give in `next`.
- `language/control-flow`: `FOR` in `next`.
- `language/constants`: how a `CONST` computes in `next`.
- `compiler/editions`: what `next` leaves out, and what only it allows.
- `compiler/lints`: the two lints.

## Impact

- **Compiler:** `crates\sema` (operators, stores, written numbers, constants, `FOR`, built-ins, lints), `crates\syntax`
  (the prefix `+`), `crates\ir`, `crates\codegen-cpp` with a new header, `num_rt.h`, that only programs of `next` get.
- **Runtime:** libqb does not change.
- **The standard module `Text`:** one line of `crates\builtins\src\text.bas` stores a negative `LONG` in an `_UNSIGNED LONG`
  for each character of four bytes, such as an emoji. It would raise error 6 in `next`, and gets a `_CAST`.
- **Programs:** one of the edition `qb64pe` keeps its C++ to the byte, apart from that line where it imports `Text`. Many programs of `next` need edits, mostly for
  fractions stored in whole numbers. The guide's programs are among them.
- **Speed:** programs of `next` that compute much with whole numbers get slower. How much is the first task.
- **Documents:** about 50 pages of the reference and its chapter on numbers, all 21 open rules of the specification,
  the guide, `CHANGELOG.md`.
