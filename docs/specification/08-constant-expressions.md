# 8. Constant expressions

A constant expression is computed when compiling. It is the value of a `CONST`. A bound, a length and an enum
member's value are constant expressions too, with the limits that their own rules give.

## 8.1 Form

### Syntax

<!-- grammar: ConstExpression ConstOperand -->
```ebnf
ConstExpression = ConstOperand { ( BinaryOperator | "^" | "ROOT" ) ConstOperand } .
ConstOperand    = { "+" | "-" | "NOT" | "_NEGATE" } ( Primary | "(" ConstExpression ")" Postfix ) .
```
<!-- end grammar -->

### Examples

```qb64
CONST size = 8, cells = size * size
CONST title$ = "Chess" + CHR$(33)
CONST side = 9 ROOT 2       ' 3
CONST half = 1 / 2          ' .5
CONST n AS LONG = 1 / 2     ' an error: a fraction for a LONG
```

### Semantics

- `const.form.1` An operand is a number, a string, a constant defined above, an enum's member, or a call of one of the
  functions below.
  Anything else is an error: a variable, a program's FUNCTION, an array's element, a list, an interpolated string.
  <!-- src: language/constants "CONST values"; language/constants "Malformed CONST expressions" -->
  <!-- test: tests\frontend\const_errors; verification\v17_e_const_func; tests\frontend\coll_literal_errors -->
- `const.form.2` These functions may be called. Any other is an error, `LEN` and `VAL` among them.
  <!-- src: language/constants "Functions in a CONST"; crates\sema\src\consteval.rs -->
  <!-- test: tests\corpus\slice\s143_const_funcs; tests\frontend\const_funcs_errors -->

  | Subject | Functions |
  |---|---|
  | Numbers | `ABS` `SGN` `INT` `FIX` `_ROUND` `_CEIL` `SQR` `EXP` `LOG` |
  | Angles | `_PI` `SIN` `COS` `TAN` `ATN` `_ACOS` `_ASIN` `_SEC` `_CSC` `_COT` `_ARCSEC` `_ARCCSC` `_ARCCOT` `_SECH` `_CSCH` `_COTH` |
  | Units of angles | `_D2R` `_D2G` `_R2D` `_R2G` `_G2D` `_G2R` |
  | Strings | `CHR$` `ASC` |
  | Colors | `_RGB` `_RGBA` `_RGB32` `_RGBA32` `_RED` `_GREEN` `_BLUE` `_ALPHA` `_RED32` `_GREEN32` `_BLUE32` `_ALPHA32` |

- `const.form.3` `_ANDALSO`, `_ORELSE` and `_NEGATE` give -1 or 0, as in a statement. An error of an operator in the right
  operand is none where that operand is not evaluated: `0 _ANDALSO 1 / 0` is 0. A type after a constant's name is in 5.5.
  <!-- src: compiler/editions "Forms only the next edition allows"; crates\sema\src\check\constants_next.rs -->
  <!-- test: crates\driver\tests\it\numbers\constants.bas; crates\driver\tests\it\editions.rs -->
- `const.form.4` `a ROOT b` is the b-th root of a. `ROOT` is an operator only here.
  <!-- src: language/constants "Functions in a CONST" -->
  <!-- test: tests\corpus\slice\s143_const_funcs -->
- `const.form.5` A sign stands before an operand as in a statement (`expr.form.1`, `expr.form.2`): `2 * +3` is 6.
  <!-- src: crates\sema\src\check\constants_next.rs -->
  <!-- test: crates\driver\tests\it\numbers\constants.bas; tests\frontend\next_constants_errors -->

## 8.2 Values

### Semantics

- `const.val.1` The operators bind and group as `expr.prec.1` to `expr.prec.4` say. `ROOT` binds as `^` does. So `2 ^ 3 ^ 2` is
  64, as in a statement.
  <!-- src: crates\syntax\src\parser\expr.rs; crates\sema\src\check\constants_next.rs -->
  <!-- test: crates\driver\tests\it\numbers\constants.bas -->
- `const.val.2` An operator computes in the type of section 7.3 and gives what it gives in a statement: with
  `CONST third = 1 / 3`, `third = 1 / 3` is -1.
  <!-- src: crates\sema\src\check\constants_next.rs -->
  <!-- test: crates\driver\tests\it\numbers\constants.bas -->
- `const.val.3` `+` joins two strings. Comparing strings is an error, and so is a string with a number.
  <!-- src: crates\sema\src\check\constants_next.rs -->
  <!-- test: tests\frontend\next_constants_errors -->
- `const.val.4` What raises an error in a statement is an error when compiling: a division by 0 with `/`, `\` or `MOD`, and a
  result that its type does not hold. So is 0 to a negative power.
  <!-- src: crates\sema\src\check\constants_next.rs -->
  <!-- test: tests\frontend\next_constants_errors -->

## 8.3 The type of a constant

### Semantics

- `const.type.1` A constant without a type has the type of its value: `STRING`; the enum of a member; for a whole number,
  that of `8 / 2` too, `_INTEGER64`, or `_UNSIGNED _INTEGER64` where only that type holds it; and else `DOUBLE`. Where it is used,
  a number counts as if it were written there (`type.lit.2`).
  <!-- src: crates\sema\src\check\constants_next.rs -->
  <!-- test: crates\driver\tests\it\numbers\constants.bas -->
- `const.type.2` A constant with a type, by `AS` or by a suffix on its name, takes only a value that the type holds. A value with
  a fraction for an integer type is an error, as in `CONST n% = 2.5`, and so are a whole number out of the type's range and
  a string for a number type or the other way round. The first value of a `STATIC` (`decl.scope.8`) follows this rule.
  <!-- src: crates\sema\src\check\constants_next.rs -->
  <!-- test: tests\frontend\next_constants_errors; crates\driver\tests\it\numbers\constants.bas -->
- `const.type.3` A constant is used with the suffix of its `CONST` or with none. With another numeric suffix it is the same
  constant, converted to that type. It is an error where an integer type does not hold its value.
  <!-- src: language/constants "CONST visibility"; crates\sema\src\check\constants_next.rs -->
  <!-- test: verification\v17_e_const_suffix_use; tests\frontend\next_constants_errors -->

- `const.type.4` The value of a function such as `SIN` is the correctly rounded one, on every platform. The functions for
  units of angles give what they give in a statement. A function gives an error where its argument or its result is out of
  range, and where a color function, `CHR$` or the position of `ASC` gets a fraction.
  <!-- src: language/constants "Functions in a CONST"; crates\sema\src\check\constants_next.rs -->
  <!-- test: crates\driver\tests\it\numbers\functions.bas; tests\frontend\next_constants_errors -->

### Remarks


A bound may hold a constant expression and is then fixed when compiling (chapter 12). The length of a `STRING * n`
is one number or one constant (chapter 4). An enum member's value has no functions (chapter 5).
