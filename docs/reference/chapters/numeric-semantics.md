# Numbers

Each number has a type, from `_BIT` to `_FLOAT`, and each operator computes in a width that depends on its operands'
types. The rules are QB64pe's, which are not always QuickBASIC's. [The edition `next`](editions.md) has rules of its own:
[Numbers in the edition next](#numbers-in-the-edition-next).

The pages of this area: [INTEGER](../entries/integer.md), [LONG](../entries/long.md),
[_INTEGER64](../entries/_integer64.md), [SINGLE](../entries/single.md), [DOUBLE](../entries/double.md),
[_FLOAT](../entries/_float.md), [_BYTE](../entries/_byte.md), [_BIT](../entries/_bit.md),
[_OFFSET](../entries/_offset.md), [_UNSIGNED](../entries/_unsigned.md), [AND](../entries/and.md),
[OR](../entries/or.md), [XOR](../entries/xor.md), [NOT](../entries/not.md), [EQV](../entries/eqv.md),
[IMP](../entries/imp.md), [MOD](../entries/mod.md), [CINT](../entries/cint.md), [CLNG](../entries/clng.md),
[_NEGATE](../entries/_negate.md).

## Literals

An integer literal without a suffix has the smallest of INTEGER, LONG and `_INTEGER64` that holds it; `-2147483648` is
an `_INTEGER64`.
<!-- src: language/numeric-semantics "Integer literal typing" -->

`&H`, `&O` and `&B` write an integer in hexadecimal, octal and binary, in either letter case. Without a suffix, the
digits are read as an INTEGER when they need at most 16 bits, as a LONG up to 32 bits and as an `_INTEGER64` up to
64, and the top bit is the sign: `&H7FFF` is 32767, `&H8000` -32768, `&HFFFF` -1 and `&H10000` 65536. With a
suffix they are read in that type: `&HFFFF&` is 65535, `&HFF%%` -1 and `&HFF~%%` 255.
<!-- src: verification\v82_m1_operators; language/numeric-semantics "Integer literal typing" -->

A number may end in an exponent: `E` makes it a SINGLE, `D` a DOUBLE and `F` a `_FLOAT`, in either letter case and
with an optional sign. `1E-3` is .001; `1.23456789E3` prints 1234.568 and `1.23456789D3` 1234.56789. `PRINT`
writes a large number with its type's letter: `1E+20`, `1D+20`.
<!-- src: language/numeric-semantics "Float literal typing"; verification\v82_m1_operators -->

## Operators

An expression applies its operators in this order, from the first to the last: `7 \ 2 * 2` is `7 \ 4`, 1, since `*`
comes before `\`. Operators of one level are applied left to right: `10 - 4 - 3` is 3 and `2 ^ 3 ^ 2` is 64.
<!-- src: verification\v82_m1_operators; language/numeric-semantics "Power" -->

| Order | Operators |
|---|---|
| 1 | `^` |
| 2 | `-` before a value (negation) |
| 3 | `*`, `/` |
| 4 | `\` |
| 5 | [`MOD`](../entries/mod.md) |
| 6 | `+`, `-` |
| 7 | `=`, `<>`, `<`, `>`, `<=`, `>=` |
| 8 | [`NOT`](../entries/not.md) |
| 9 | [`_NEGATE`](../entries/_negate.md) |
| 10 | [`AND`](../entries/and.md) |
| 11 | [`OR`](../entries/or.md) |
| 12 | [`XOR`](../entries/xor.md) |
| 13 | [`EQV`](../entries/eqv.md) |
| 14 | [`IMP`](../entries/imp.md) |
| 15 | [`_ANDALSO`](../entries/_andalso.md) |
| 16 | [`_ORELSE`](../entries/_orelse.md) |
<!-- src: read: crates\syntax\src\parser\expr.rs:11-60; verification\v82_m1_operators -->

A negation comes after `^`, so `-2 ^ 2` is -4. A minus right after `^` belongs to the exponent: `2 ^ -1` is .5.
`NOT` takes everything up to the comparisons, so `NOT 1 = 2` is `NOT (1 = 2)`, -1; but `NOT 0 AND 0` is
`(NOT 0) AND 0`, 0. There is no `+` before a value: `PRINT +5` is a compile error.
<!-- src: verification\v82_m1_operators; verification\v24_j_power_unary; verification\v15_plus_number -->

## Comparisons

A comparison gives -1 when it is true and 0 when it is false, as a LONG, so it can take part in arithmetic:
`(2 > 1) * 5` is -5. Comparisons are applied left to right like other operators: `3 > 2 > 1` is `(3 > 2) > 1`,
which is `-1 > 1`, 0.
<!-- src: language/numeric-semantics "Comparisons"; verification\v82_m1_operators -->

Two strings compare byte by byte, by the codes of their characters: `"B" < "a"` is true, since 66 is less than 97,
and `"a" = "A"` is false. A string that starts a longer one is the smaller: `"ab" < "abc"` and `"a" < "a "` are
true. A string compared with a number is a compile error.
<!-- src: language/numeric-semantics "Comparisons"; verification\v82_m1_operators -->

## Arithmetic

`+`, `-` and `*` on integers compute in 32 bits, or 64 with an `_INTEGER64`, and wrap on overflow with no error.
<!-- src: language/numeric-semantics "Integer arithmetic width" -->

`/` always gives a float; between integers it computes in `_FLOAT` and prints with DOUBLE's 16 digits. `\` and `MOD`
round their operands half to even, then truncate toward zero.
<!-- src: language/numeric-semantics "Division"; language/numeric-semantics "Integer division and MOD"; tests\reference\examples\mod_1 -->

A divisor of 0 in `\` or `MOD` raises error 11, which `ON ERROR` traps; in QB64pe's build it ends the program.
<!-- src: language/numeric-semantics "Integer division and MOD"; D-052 -->

`^` is computed left to right at run time, and in a `CONST` right to left.
<!-- src: language/numeric-semantics "Power"; language/constants "Warning for a chained power in a CONST" -->

## Storing and printing

A float stored into an integer variable is rounded half to even, as `CINT` rounds: `CINT(2.5)` is 2 and `CINT(3.5)` is
4.
<!-- src: language/numeric-semantics "Storing into an integer variable"; tests\reference\examples\cint_1 -->

`PRINT` of a number writes `STR$` of the value in the type it was computed in, followed by one space.
<!-- src: language/numeric-semantics "Printing numbers" -->

`NOT`, `AND`, `OR`, `XOR`, `EQV` and `IMP` work bit by bit on integers, a float first rounded to an integer. A true
comparison is -1, all bits set, so `AND` of two true comparisons is -1.
<!-- src: language/numeric-semantics "Logical operators"; tests\reference\examples\and_1 -->

## Numbers in the edition next

These rules replace the ones above in every file of a program of the edition `next`. What this section does not name stays as
it is.
<!-- src: crates\sema\src\check\numbers.rs -->

**Whole numbers compute in 64 bits.** `+`, `-`, `*`, `\` and `MOD` compute in `_INTEGER64`, whatever the operands' types: with
`days` an INTEGER of 30, `days * 24 * 60 * 60 * 1000` is 2592000000. With an `_UNSIGNED _INTEGER64` operand the result is one
too. A result that does not fit raises error 6.
<!-- src: crates\driver\tests\it\numbers\whole.bas; crates\driver\tests\it\numbers\generated_operators.bas -->

**A store checks the range.** A whole number that the target's type does not hold raises error 6, and the target keeps its
value. This holds for an assignment, an argument, a FUNCTION's result, an item, a key and a member. [`_CAST`](../entries/_cast.md)
gives the low bits without an error, and `AND` keeps a value in range: `h = (k * 16777619) AND &HFFFFFFFF` for an
`_UNSIGNED LONG`.
<!-- src: crates\driver\tests\it\numbers\whole.bas; crates\driver\tests\it\numbers\generated_stores.bas -->

**Whole numbers compare by value.** -2 is less than 1, also when one is a LONG and the other an `_UNSIGNED _INTEGER64`.
<!-- src: crates\driver\tests\it\numbers\whole.bas -->

**Fractions compute in DOUBLE.** Two SINGLEs compute in SINGLE, and anything with a `_FLOAT` in `_FLOAT`. `/` and `^` of two whole
numbers give a DOUBLE. A comparison is made in the same type, and a result prints in the type it was computed in.
<!-- src: crates\driver\tests\it\numbers\written.bas -->

**A fraction does not become a whole number by itself.** Where a whole number is needed, a value of type SINGLE, DOUBLE or
`_FLOAT` is a compile error, whatever it is when the program runs: in a store, an argument, a FUNCTION's result, an index, a
bound, the operands of `\` and `MOD`, and the number of `ON … GOTO`. `avg = sum / n` with `avg` a LONG says: "`avg` holds whole
numbers and this may be a fraction: declare it `AS DOUBLE`, divide with `\`, or write `CLNG(…)`, `INT(…)` or `FIX(…)`". A
written number that is whole, such as `1E3`, is no fraction. `READ` and `INPUT` round a fraction that they read.
<!-- src: tests\frontend\next_fractions_errors.bas -->

**`/` by 0 raises error 11**, as `\` and `MOD` do.
<!-- src: crates\driver\tests\it\numbers\finite.bas -->

**No result is infinite.** A computed fraction that is infinite or no number raises error 6 where it is stored, printed,
compared, passed or turned into text. So does a value too large for the SINGLE or DOUBLE it is stored in. On the way it may
be infinite: with `d` at 1D+308, `1 / (d * 10)` is 0.
<!-- src: crates\driver\tests\it\numbers\finite.bas -->

**A written number takes the type beside it.** `2.1` is a SINGLE beside a SINGLE and where it is stored in one, so `s = 2.1` is
true after `s = 2.1`. It is a `_FLOAT` beside a `_FLOAT`, and a DOUBLE everywhere else. A `-`, parentheses and the name of a
`CONST` without a type change nothing. A whole number that a SINGLE does not hold exactly, such as 16777217, is a DOUBLE
beside one. A suffix or the exponent letter `D` or `F` gives the number a type of its own; `E` does not.
<!-- src: crates\driver\tests\it\numbers\written.bas -->

**The bit operators work on whole numbers.** `AND`, `OR`, `XOR`, `EQV`, `IMP` and `NOT` with a value that may be a fraction are
compile errors: "compare it, as in `d <> 0`, or write `CLNG(…)`, `INT(…)` or `FIX(…)`". For `flags AND 2 ^ k` the message names
`_SHL(1, k)`. Two unsigned operands give the wider one's type, and `NOT` of an unsigned number changes only that number's bits:
`NOT b` is 254 for an `_UNSIGNED _BYTE` of 1. With an `_UNSIGNED _INTEGER64` operand the result is one too, and any other result is an
`_INTEGER64`.
<!-- src: crates\driver\tests\it\numbers\bits.bas; tests\frontend\next_bits_errors.bas -->

**A fraction is true when it is not 0.** `_ANDALSO`, `_ORELSE` and `_NEGATE` take an operand as `IF` does: `.4 _ANDALSO 1` is -1.
<!-- src: crates\driver\tests\it\numbers\bits.bas -->

**A `+` may stand before a number**, and changes nothing: `PRINT +5; 5 * +3`. A `+` or `-` before a string is a compile error,
also after another operator, as in `"a" + - -"b"`.
<!-- src: crates\driver\tests\it\numbers\bits.bas; tests\frontend\next_bits_errors.bas -->

**A `CONST` computes as a statement does** ([Constants in the edition next](constants.md#constants-in-the-edition-next)).
<!-- src: crates\driver\tests\it\numbers\constants.bas -->

Two [lints](lints.md) warn of numbers in `next` only: `power-chain` for `2 ^ 3 ^ 2`, and `computed-equality` for `x + y = .3`.
<!-- src: tests\frontend\lints_next_warnings_next.bas -->

**`&H`, `&O` and `&B` write the number their digits say.** `&HFFFF` is 65535, never -1, also in a
`CONST`, as an enum member's value and in `STRING * n`.
<!-- src: crates\driver\tests\it\numbers\written.bas -->

These are compile errors:

- A written number where it does not fit, as `i = 70000` with an INTEGER: "`70000` does not fit an `INTEGER`, which holds
  -32768 to 32767". When the unsigned type of the same width holds it, the message names that type: "`AS _UNSIGNED INTEGER`
  holds it". A computed number, as in `i = 300 * 300`, raises error 6 when it runs.
  <!-- src: tests\frontend\next_numbers_errors.bas; crates\driver\tests\it\numbers\whole.bas -->
- A number that its own suffix's type does not hold, as `&HFF%%`.
  <!-- src: tests\frontend\next_numbers_errors.bas -->
- A 32-bit color in a LONG, as `c = _RGB32(255, 0, 0)` or `c = Red`: "`Red` is a 32-bit color, which a `LONG` does not hold:
  declare `c` `AS _UNSIGNED LONG`".
  <!-- src: tests\frontend\next_numbers_errors.bas -->

A check is made only where the types do not already say that the result fits. `a(i + 1)` needs none. A loop that does little
but add up a total takes about four times as long in a default build, and 1.1 times with `-O2`; other loops take up to 1.8
times as long in a default build.
<!-- src: tests\frontend\next_numbers_cpp.bas; docs\studies\archive\69-numbers-in-next.md -->
