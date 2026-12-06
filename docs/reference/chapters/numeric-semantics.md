# Numbers

Each number has a type, from `_BIT` to `_FLOAT`, and each operator computes in a width that depends on its operands'
types. The rules are QB64pe's, which are not always QuickBASIC's.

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
