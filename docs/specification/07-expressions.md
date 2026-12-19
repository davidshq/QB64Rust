# 7. Expressions

An expression computes a value. Every expression has a type, known when compiling.

This chapter says how operators group, in which type they compute, in which order their operands are evaluated,
and what they give. What a name, a call, a member, a list or an interpolated string gives is said in the chapters on
those, and an interpolated string in chapter 6; their syntax is shown here.

## 7.1 Form

### Syntax

<!-- grammar: Expression Tail Operation Operand PowerOperand PrefixOperator BinaryOperator OtherOperator Primary ValueStart OtherStart NewRecord NewField Postfix Selector Arguments FileArguments Argument TypeArgument TypeWord ListLiteral InterpolatedString -->
```ebnf
Expression     = Operand Tail .
Tail           = { Operation } .
Operation      = BinaryOperator Operand | "^" PowerOperand .
Operand        = { PrefixOperator } Primary .
PowerOperand   = [ ( "-" { "+" } | "NOT" ) { PrefixOperator } ] Primary .
PrefixOperator = "-" { "+" } | "NOT" | "_NEGATE" .
BinaryOperator = "=" | OtherOperator .
OtherOperator  = ( "+" | "-" ) { "+" } | "*" | "/" | "\" | "MOD" | "<>" | "<" | ">" | "<=" | ">="
               | "AND" | "OR" | "XOR" | "EQV" | "IMP" | "_ANDALSO" | "_ORELSE" .
Primary            = ( string | ValueStart | value_name [ Arguments ] ) Postfix .
ValueStart         = ListLiteral | "(" Expression ")" | OtherStart .
OtherStart         = number | InterpolatedString | "INPUT$" FileArguments | enum_function Arguments
                   | NewRecord | "NOTHING" .
NewRecord          = "NEW" name [ "(" [ NewField { "," NewField } [ "," ] ] ")" ] .
NewField           = name "=" Expression .
Postfix            = { Selector } .
Selector           = "." name [ Arguments ] | "[" Expression "]" .
Arguments          = "(" [ Argument ] { "," [ Argument ] } ")" .
FileArguments      = "(" [ Argument ] "," "#" Argument { "," [ Argument ] } ")" .
Argument           = [ "BYREF" ] Expression | TypeArgument .
TypeArgument       = [ "_UNSIGNED" ] ( TypeWord | ( "STRING" | "_BIT" ) "*" number ) .
TypeWord           = "_BIT" | "_BYTE" | "INTEGER" | "LONG" | "_INTEGER64" | "_OFFSET"
                   | "SINGLE" | "DOUBLE" | "_FLOAT" | "STRING" | "_MEM" .
ListLiteral        = "[" [ Expression { "," Expression } ] "]" .
InterpolatedString = interp_start { interp_text | "{" Expression "}" } interp_end .
```
<!-- end grammar -->

### Examples

```qb64
PRINT 5 + +3        ' 8
PRINT 5 * - -3      ' 15
PRINT +5            ' an error: no + starts an operand
PRINT 2 ^ _NEGATE 1 ' an error: _NEGATE may not follow ^
```

### Semantics

- `expr.form.1` (open: Q1) A `+` before an operand stands only after another `+` or `-`, and then has no effect: `5 + +3` is 8
  and `5 - +3` is 2. `PRINT +5` and `5 * +3` are errors.
  <!-- open: Q1 -->
  <!-- src: crates\syntax\src\parser\expr.rs -->
  <!-- test: crates\syntax\tests\it\grammar.rs -->
- `expr.form.2` (open: Q2) Two `-` directly after a binary operator have no effect, whatever the operand's type: `5 * - -3` is
  15, and `"a" + - -"b"` is `"ab"`, though `-"b"` alone is an error.
  <!-- open: Q2 -->
  <!-- src: crates\syntax\src\parser\expr.rs; crates\sema\src\check\ops.rs -->
  <!-- test: none -->

### Not fixed

- `expr.form.3` An implementation may limit how deep an expression nests. QB64Rust's limit is 1,000 levels. A chain
  such as `a + b + c` nests one level for each operator.
  <!-- src: crates\syntax\src\parser\expr.rs -->
  <!-- test: none -->

## 7.2 Precedence

### Examples

```qb64
PRINT 7 \ 2 * 2     ' 1: the same as 7 \ (2 * 2)
PRINT NOT 1 = 2     ' -1: the same as NOT (1 = 2)
```

### Semantics

- `expr.prec.1` The operators bind in this order, the tightest first.
  <!-- src: crates\syntax\src\parser\expr.rs -->
  <!-- test: crates\syntax\tests\it\parser.rs -->

  | Level | Operators |
  |---|---|
  | 1 | `^` |
  | 2 | prefix `-` |
  | 3 | `*` `/` |
  | 4 | `\` |
  | 5 | `MOD` |
  | 6 | `+` `-` |
  | 7 | `=` `<>` `<` `>` `<=` `>=` |
  | 8 | `NOT` |
  | 9 | `_NEGATE` |
  | 10 | `AND` |
  | 11 | `OR` |
  | 12 | `XOR` |
  | 13 | `EQV` |
  | 14 | `IMP` |
  | 15 | `_ANDALSO` |
  | 16 | `_ORELSE` |

- `expr.prec.2` (open: Q9) Binary operators of one level group from the left. `2 ^ 3 ^ 2` is `(2 ^ 3) ^ 2`, 64. `3 > 2 > 1` is
  `(3 > 2) > 1`, 0.
  <!-- open: Q9 -->
  <!-- src: language/numeric-semantics "Power"; language/numeric-semantics "Logical operators" -->
  <!-- test: tests\differential\ops\pow.bas; crates\syntax\tests\it\parser.rs -->
- `expr.prec.3` A prefix operator's operand reaches as far right as operators of its own level or tighter go, also
  when the prefix operator stands to the right of a tighter binary operator. So `-2 ^ 2` is `-(2 ^ 2)`, -4, and
  `2 * NOT 1 + 3` is `2 * (NOT (1 + 3))`, -10.
  <!-- src: crates\syntax\src\parser\expr.rs -->
  <!-- test: crates\syntax\tests\it\parser.rs; verification\v57_e09_power_not.bas -->
- `expr.prec.4` Exception: a `-` that is the right operand of `^` takes only what follows up to the next operator
  other than `^`, and so does a `NOT` after that `-`. `2 ^ -3 * 4` is `(2 ^ (-3)) * 4`, .5. `2 ^ -NOT 1 + 3` is
  `(2 ^ (-(NOT 1))) + 3`, 7.
  <!-- src: crates\syntax\src\parser\expr.rs -->
  <!-- test: verification\v24_j_power_unary.bas; tests\corpus\slice\s51_power_unary.bas -->

## 7.3 Types of operands

### Semantics

- `expr.type.1` With two strings, `+` joins them, and the six comparisons compare them. Every other operator with a
  string operand is an error. So is a string with a number.
  <!-- src: language/numeric-semantics "Comparisons"; crates\sema\src\check\ops.rs -->
  <!-- test: tests\differential\str\concat.bas; tests\differential\str\compare.bas -->
- `expr.type.2` (open: Q3) With numbers, the operator computes in one type, the *computing type*, to which both operands are
  first converted. So a `LONG` of 16777217 plus a `SINGLE` of 0 computes in `SINGLE`, and prints 1.677722E+07.
  <!-- open: Q3 -->
  <!-- src: crates\sema\src\check\ops.rs; language/numeric-semantics "Division"; language/numeric-semantics "Power" -->
  <!-- test: tests\differential\ops\add.bas; tests\differential\ops\div.bas -->

  | Operator | Operands | Computing type |
  |---|---|---|
  | `+` `-` `*` | both integers | `expr.type.3` |
  | `+` `-` `*` | one or both floating-point | The widest floating-point type among them; an integer's width does not count |
  | `/` | both integers | `_FLOAT` |
  | `/` | one or both floating-point | The widest floating-point type among them |
  | `^` | any | `_FLOAT` |
  | `\` `MOD` `AND` `OR` `XOR` `_ANDALSO` `_ORELSE` | any | `expr.type.3`, with a floating-point operand first rounded to `_INTEGER64` |
  | comparisons | both floating-point | `expr.type.4` |
  | comparisons | otherwise | As for `+` |

- `expr.type.3` For two integers the computing type is the first of these that fits: `_UNSIGNED _INTEGER64` if either
  operand has that type; `_INTEGER64` if either has that type; `_UNSIGNED LONG` if either has that type; else `LONG`.
  <!-- src: language/numeric-semantics "Arithmetic with unsigned, narrow and bit operands" -->
  <!-- test: tests\differential\ops\add.bas; tests\differential\ops\mul.bas -->
- `expr.type.4` (open: Q4) A comparison of two floating-point operands computes in the *narrower* of their two types. A `SINGLE`
  set to 2.1 is equal to 2.1.
  <!-- open: Q4 -->
  <!-- src: language/numeric-semantics "Comparisons" -->
  <!-- test: tests\differential\ops\eq.bas -->
- `expr.type.5` `EQV` and `IMP` work as `AND` does, but first complement the left operand in its own width, or in 32
  bits if it is narrower.
  <!-- src: language/numeric-semantics "Arithmetic with unsigned, narrow and bit operands" -->
  <!-- test: tests\differential\ops\eqv.bas; tests\differential\ops\imp.bas -->
- `expr.type.6` A prefix operator computes in its operand's type, or in `LONG` if that is an integer type of fewer
  than 32 bits. `NOT` and `_NEGATE` first round a floating-point operand to `_INTEGER64`.
  <!-- src: crates\sema\src\check\ops.rs; language/numeric-semantics "Logical operators" -->
  <!-- test: tests\differential\unary\unary.bas -->
- `expr.type.7` A comparison has the type `LONG`.
  <!-- src: language/numeric-semantics "Comparisons" -->
  <!-- test: tests\differential\ops\eq.bas -->
- `expr.type.8` (open: Q5) Every other operator with an integer result *reports* the type `_INTEGER64`, or `_UNSIGNED
  _INTEGER64` when its operands are all unsigned and one has 64 bits. The reported type decides how the value prints
  and what an operation around it gives, but not how wide the operation computes. With `i` an `INTEGER` holding 2,
  `i ^ .5` prints 1.414214 and `(i + 0) ^ .5` prints 1.414213562373095.
  <!-- open: Q5 -->
  <!-- src: language/numeric-semantics "Arithmetic with unsigned, narrow and bit operands" -->
  <!-- test: tests\differential\ops\add.bas -->
- `expr.type.9` The result of `^` reports the widest of its operands' types, where an integer of up to 16 bits counts
  as `SINGLE`, one of up to 32 bits as `DOUBLE` and a wider one as `_FLOAT`.
  <!-- src: language/numeric-semantics "Power"; crates\sema\src\check\ops.rs -->
  <!-- test: tests\differential\ops\pow.bas -->
- `expr.type.10` With an `_OFFSET` operand, `^` is an error. `/`, and `*` with a floating-point operand, compute in
  `_FLOAT` and round the result to an integer. Every other operator computes on integers, a floating-point operand
  rounded first. The result is an `_OFFSET`, unsigned unless an `_OFFSET` operand is signed, and a comparison's is
  `LONG`. With `o` an `_OFFSET` holding 10, `o / 4` is 2.
  <!-- src: language/numeric-semantics "_OFFSET operands" -->
  <!-- test: verification\v21_x28_offset_power.bas -->
- `expr.type.11` A `_BIT * n` operand takes part as a `LONG` when n is at most 32, and as an `_INTEGER64` above; an
  `_UNSIGNED _BIT * n` as the unsigned type of the same width. Where `expr.type.8` and `expr.type.9` count an
  operand's bits, a `_BIT * n` counts n.
  <!-- src: crates\sema\src\lib.rs; language/numeric-semantics "Arithmetic with unsigned, narrow and bit operands" -->
  <!-- test: tests\differential\ops\add.bas -->

## 7.4 Order of evaluation

### Semantics

- `expr.order.1` The left operand is evaluated before the right one.
  <!-- src: language/evaluation-order "Which parts the order applies to" -->
  <!-- test: verification\v69_a_operands.bas -->
- `expr.order.2` A number in a variable is read in that order: if `n` is 1 and `F` sets `n` to 10 and gives 0, then
  `n + F` is 1.
  <!-- src: language/evaluation-order "Which parts the order applies to" -->
  <!-- test: verification\v69_a_operands.bas -->
- `expr.order.3` (open: Q6) A string in a variable is read when the strings are joined, after both operands are evaluated: if
  `s` is `"old"` and `G` sets `s` to `"new"` and gives `""`, then `s + G` is `"new"`.
  <!-- open: Q6 -->
  <!-- src: language/evaluation-order "Parts are evaluated in the Windows build's order on every platform" -->
  <!-- test: none -->
- `expr.order.4` The right operand of `_ANDALSO` is not evaluated when the left one is 0, nor that of `_ORELSE` when
  the left one is not 0. The left one is rounded first, so `0.4 _ANDALSO F` does not call `F`.
  <!-- src: language/numeric-semantics "Logical operators"; language/evaluation-order "Orders the C++ already fixes stay as they are" -->
  <!-- test: tests\differential\ops\andalso.bas; tests\differential\ops\orelse.bas -->

## 7.5 Results

### Examples

```qb64
PRINT 1 / 3         ' .3333333333333333
PRINT "ab" < "abc"  ' -1
PRINT -7 \ 2        ' -3
```

### Semantics

- `expr.val.1` (open: Q10) `+`, `-` and `*` on integers wrap in two's complement. No error is raised. With `x` a `LONG` holding
  2147483647, `x + 1` is -2147483648.
  <!-- open: Q10 -->
  <!-- src: language/numeric-semantics "Integer arithmetic width" -->
  <!-- test: verification\v11_wrap_o2.bas -->
- `expr.val.2` `\` divides and drops the fraction, so `-7 \ 2` is -3. `MOD` gives the remainder with the sign of the
  left operand, so `-7 MOD 3` is -1.
  <!-- src: language/numeric-semantics "Integer division and MOD" -->
  <!-- test: tests\differential\ops\idiv.bas; tests\differential\ops\mod.bas -->
- `expr.val.3` (open: Q7) `/` by 0 raises no error. It gives infinity with the sign of the left operand, and 0 / 0 gives NaN.
  <!-- open: Q7 -->
  <!-- src: crates\sema\src\check\ops.rs -->
  <!-- test: none -->
- `expr.val.4` Wherever a rule rounds, it rounds to the nearest integer, and a half to the even one: `2.5 \ 1` is 2
  and `3.5 \ 1` is 4.
  <!-- src: language/numeric-semantics "Integer division and MOD"; language/numeric-semantics "Logical operators" -->
  <!-- test: tests\differential\ops\idiv.bas -->
- `expr.val.5` `NOT`, `AND`, `OR`, `XOR`, `EQV` and `IMP` work on each bit. `a IMP b` is `(NOT a) OR b`.
  <!-- src: language/numeric-semantics "Logical operators" -->
  <!-- test: tests\differential\ops\imp.bas; tests\differential\ops\xor.bas -->
- `expr.val.6` A comparison, `_ANDALSO` and `_ORELSE` give -1 for true and 0 for false. `_NEGATE` gives -1 for 0, and
  0 for any other value.
  <!-- src: language/numeric-semantics "Comparisons"; language/numeric-semantics "Logical operators" -->
  <!-- test: tests\differential\ops\eq.bas; tests\differential\ops\andalso.bas -->
- `expr.val.7` Strings compare byte by byte. A string that starts a longer one is the smaller.
  <!-- src: language/numeric-semantics "Comparisons" -->
  <!-- test: tests\differential\str\compare.bas -->

### Exceptions

- `expr.val.8` A right operand of 0 raises error 11 in `\` and `MOD`. If the program goes on, the result is 0.
  <!-- src: language/numeric-semantics "Integer division and MOD" -->
  <!-- test: verification\v02b_idiv_zero.bas; verification\v17_g_mod_zero.bas -->
- `expr.val.9` The smallest value of a signed computing type divided by -1 raises error 6 with `\`, and gives 0 with
  `MOD`.
  <!-- src: language/numeric-semantics "Integer division and MOD" -->
  <!-- test: verification\v17_g_long_min_div.bas; verification\v17_g_int64_min_div.bas -->
- `expr.val.10` `^` with a negative left operand and a right one that is not whole raises error 5. So does 0 to a
  negative power.
  <!-- src: language/numeric-semantics "Power" -->
  <!-- test: none -->

### Not fixed

- `expr.val.11` (open: Q8) Where `expr.type.2` rounds a floating-point operand that is beyond the range of `_INTEGER64`, the
  result is implementation-defined. On x86-64 Windows, with `d` at 1D+30, `d \ 1` gives -9223372036854775808 and
  `d AND 1` gives 0. No error is raised.
  <!-- open: Q8 -->
  <!-- src: crates\sema\src\check\ops.rs -->
  <!-- test: none -->
- `expr.val.12` The text that `PRINT` writes for infinity and NaN is implementation-defined.
  <!-- src: language/numeric-semantics "Printing numbers" -->
  <!-- test: none -->

### Remarks

The rules marked open describe what the compiler does today; their questions, Q1 to Q10, are in
`docs\studies\67-language-specification.md` §7. Q11, a fraction stored in an integer, belongs to
conversions (`conv.num.1`). A ruling on Q3, Q4, Q5 or Q10 changes how numbers work in `next` as a whole; the study says that those
need a study of their own.
