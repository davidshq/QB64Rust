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

- `const.form.3` `_ANDALSO`, `_ORELSE` and `_NEGATE` give -1 or 0, as in a statement: each operand counts as a whole
  number, a fraction rounded half to even. Both operands are evaluated. A type after a constant's name is in 5.5.
  <!-- src: compiler/editions "Forms only the next edition allows" -->
  <!-- test: crates\sema\src\consteval.rs; crates\driver\tests\it\editions.rs -->
- `const.form.4` `a ROOT b` is the b-th root of a. `ROOT` is an operator only here.
  <!-- src: language/constants "Functions in a CONST" -->
  <!-- test: tests\corpus\slice\s143_const_funcs -->
- `const.form.5` (open: Q1) A `+` before an operand stands only after another `+` or `-`, as `expr.form.1` says:
  `2 * +3` is an error.
  <!-- open: Q1 -->
  <!-- src: language/constants "Malformed CONST expressions"; crates\sema\src\check\constants.rs -->
  <!-- test: tests\frontend\const_errors -->

## 8.2 Values

### Semantics

- `const.val.1` (open: Q9) The operators bind as `expr.prec.1` says, but `^` groups from the right: `2 ^ 3 ^ 2` is 512.
  <!-- open: Q9 -->
  <!-- src: language/constants "CONST values"; language/constants "Warning for a chained power in a CONST" -->
  <!-- test: tests\frontend\const_rulings_typed; crates\sema\src\consteval.rs -->
- `const.val.2` (open: Q9) `+`, `-` and `*` on integers, `\`, `MOD` and the logical operators compute in 64 bits. `/` and `^` compute
  in `_FLOAT`. So `2147483647 * 2` is 4294967294, where the same expression outside a `CONST` is -2.
  <!-- open: Q9 -->
  <!-- src: language/constants "CONST values" -->
  <!-- test: tests\frontend\const_rulings_typed; verification\v45_a_precision -->
- `const.val.3` `+` joins two strings. Comparing strings is an error, and so is a string with a number.
  <!-- src: language/constants "CONST values" -->
  <!-- test: verification\v17_e_const_str_cmp; verification\v17_e_const_numeric_string_mix -->
- `const.val.4` Division by 0 with `/`, `\` or `MOD` is an error when compiling. So is 0 to a negative power.
  <!-- src: language/constants "CONST values" -->
  <!-- test: verification\v17_e_const_div0; verification\v17_e_const_fdiv0; verification\v17_e_const_mod0 -->

### Remarks

The compiler warns about two `^` in a row in a `CONST`, since the same line gives another value outside one.

## 8.3 The type of a constant

### Semantics

- `const.type.1` A constant without a type suffix has the type of its value: `STRING`; the enum of a member;
  `_INTEGER64` for a whole number in its range; otherwise `DOUBLE` or, where the value's text needs an exponent,
  `_FLOAT`.
  <!-- src: language/constants "CONST values" -->
  <!-- test: tests\frontend\const_rulings_typed; verification\v17_e_const_print_type -->
- `const.type.2` A type suffix on the name converts the value as an assignment does: after `CONST n% = 2.5`, `n` is 2. A
  `$` with a number, or a numeric suffix with a string, is an error.
  <!-- src: language/constants "CONST values"; language/constants "Suffixed constants inside a CONST" -->
  <!-- test: verification\v17_e_const_int_float; verification\v17_e_const_num_suffix_str; verification\v17_e_const_str_suffix_num -->
- `const.type.3` A constant is used with the suffix of its `CONST` or with none. With another numeric suffix it is the same
  constant, converted to that type.
  <!-- src: language/constants "CONST visibility"; language/constants "CONST values" -->
  <!-- test: verification\v17_e_const_suffix_use; verification\v21_g_const_suffix -->

- `const.type.4` The value of a function such as `SIN` is the correctly rounded one, on every platform.
  <!-- src: language/constants "Functions in a CONST" -->
  <!-- test: tests\corpus\slice\s143_const_funcs -->

### Remarks


A bound may hold a constant expression and is then fixed when compiling (chapter 12). The length of a `STRING * n`
is one number or one constant (chapter 4). An enum member's value has no functions (chapter 5).
