# Constants

`CONST` names a value computed when the program is compiled. Every program also has the constants of QB64pe's
auto-included file, and `$COLOR` adds the color names.

The pages of this area: [CONST](../entries/const.md), [$COLOR](../entries/meta-color.md),
[OPTION](../entries/option.md).

## Values

A constant is computed as QB64pe's constant evaluator computes it: integer arithmetic in 64 bits, `/` in floating
point, `^` from right to left. An integer result is an `_INTEGER64`.
<!-- src: language/constants "CONST values"; tests\reference\examples\const_1 -->

A `CONST` may call the functions of QB64pe's evaluator's list. Where the value of a math function depends on the
machine's library, the constant takes a correctly rounded value.
<!-- src: language/constants "Functions in a CONST"; D-026 -->

A chain of `^` without parentheses gets a warning: a `CONST` computes it from right to left, a statement from left to
right.
<!-- src: language/constants "Warning for a chained power in a CONST"; tests\reference\examples\const_1 -->

## Constants in the edition next

In a program of [the edition `next`](editions.md), an operator gives in a `CONST` what it gives in a statement
([Numbers in the edition next](numeric-semantics.md#numbers-in-the-edition-next)). `^` groups from the left, so
`CONST c = 2 ^ 3 ^ 2` is 64. `CONST third = 1 / 3` is a DOUBLE, and `third = 1 / 3` is true.
<!-- src: crates\driver\tests\it\numbers\constants.bas -->

A constant without a type is a whole number when its value is whole, that of `8 / 2` too, and otherwise a DOUBLE. Where it is
used, it counts as the number written there.
<!-- src: crates\driver\tests\it\numbers\constants.bas; crates\driver\tests\it\numbers\written.bas -->

These are compile errors:

- What raises an error in a statement: a division by 0, and a result that is too large, as `9223372036854775807 + 1`.
  <!-- src: tests\frontend\next_constants_errors.bas -->
- A value with a fraction for a whole-number type, as `CONST small% = 2.5`: "`small%` holds whole numbers and this is a fraction:
  declare it `AS DOUBLE`, divide with `\`, or write `_ROUND(…)`, `INT(…)` or `FIX(…)`". `CLNG` may not stand in a `CONST`.
  <!-- src: tests\frontend\next_constants_errors.bas -->
- A whole number that the type does not hold, as `CONST b%% = 200`.
  <!-- src: tests\frontend\next_constants_errors.bas -->

The first value of a [`STATIC`](../entries/static.md) variable follows the same rules.
<!-- src: tests\frontend\next_constants_errors.bas -->

## Where a constant is known

A constant is known from its line to the end of its body. The main module's constants are known in the procedures
below them.
<!-- src: language/constants "CONST visibility" -->

The constants of `beforefirstline.bi` are known everywhere, as if their lines stood above the program's first line;
[the appendix](../appendix-constants.md) lists them.
<!-- src: language/constants "Constants of the auto-included file" -->

`OPTION _EXPLICIT` makes every variable used without a declaration a compile error, in the whole program.
<!-- src: language/constants "OPTION _EXPLICIT" -->
