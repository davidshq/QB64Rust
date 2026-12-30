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
PowerOperand   = [ ( "+" | "-" | "NOT" ) { PrefixOperator } ] Primary .
PrefixOperator = "+" | "-" | "NOT" | "_NEGATE" .
BinaryOperator = "=" | OtherOperator .
OtherOperator  = "+" | "-" | "*" | "/" | "\" | "MOD" | "<>" | "<" | ">" | "<=" | ">="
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
PRINT 5 * +3        ' 15
PRINT -"a"          ' an error: a sign stands before a number
PRINT 2 ^ _NEGATE 1 ' an error: _NEGATE may not follow ^
```

### Semantics

- `expr.form.1` A prefix `+` has no effect: `+5` is 5, and its type is the operand's.
  <!-- src: crates\syntax\src\parser\expr.rs; crates\sema\src\check\expr.rs -->
  <!-- test: crates\driver\tests\it\numbers\bits.bas; crates\syntax\tests\it\parser.rs -->
- `expr.form.2` A prefix `+` or `-` before a string is an error, also after another operator: `"a" + - -"b"`. Before a number,
  two `-` directly after a binary operator have no effect: `5 * - -3` is 15.
  <!-- src: crates\sema\src\check\expr.rs -->
  <!-- test: tests\frontend\next_bits_errors; crates\driver\tests\it\numbers\bits.bas -->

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
  | 2 | prefix `+` and `-` |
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

- `expr.prec.2` Binary operators of one level group from the left. `2 ^ 3 ^ 2` is `(2 ^ 3) ^ 2`, 64. `3 > 2 > 1` is
  `(3 > 2) > 1`, 0.
  <!-- src: language/numeric-semantics "Power"; language/numeric-semantics "Logical operators" -->
  <!-- test: tests\differential\ops\pow.bas; crates\syntax\tests\it\parser.rs -->
- `expr.prec.3` A prefix operator's operand reaches as far right as operators of its own level or tighter go, also
  when the prefix operator stands to the right of a tighter binary operator. So `-2 ^ 2` is `-(2 ^ 2)`, -4, and
  `2 * NOT 1 + 3` is `2 * (NOT (1 + 3))`, -10.
  <!-- src: crates\syntax\src\parser\expr.rs -->
  <!-- test: crates\syntax\tests\it\parser.rs; verification\v57_e09_power_not.bas -->
- `expr.prec.4` Exception: a `+` or `-` that is the right operand of `^` takes only what follows up to the next operator
  other than `^`, and so does a `NOT` after that sign. `2 ^ -3 * 4` is `(2 ^ (-3)) * 4`, .5. `2 ^ -NOT 1 + 3` is
  `(2 ^ (-(NOT 1))) + 3`, 7.
  <!-- src: crates\syntax\src\parser\expr.rs -->
  <!-- test: verification\v24_j_power_unary.bas; tests\corpus\slice\s51_power_unary.bas -->

## 7.3 Types of operands

### Semantics

- `expr.type.1` With two strings, `+` joins them, and the six comparisons compare them. Every other operator with a
  string operand is an error. So is a string with a number.
  <!-- src: language/numeric-semantics "Comparisons"; crates\sema\src\check\ops.rs -->
  <!-- test: tests\differential\str\concat.bas; tests\differential\str\compare.bas -->
- `expr.type.2` With numbers, the operator computes in one type, the *computing type*, to which both operands are first
  converted. The result has that type, unless a rule below says otherwise. So a `LONG` of 16777217 plus a `SINGLE` of 0
  computes in `DOUBLE`, and prints 16777217.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\written.bas -->

  | Operator | Operands | Computing type |
  |---|---|---|
  | `+` `-` `*` `\` `MOD` | both integers | `expr.type.3` |
  | `+` `-` `*` `/` `^` | one or both floating-point | `SINGLE` for two `SINGLE`s, `_FLOAT` when either is a `_FLOAT`, else `DOUBLE` |
  | `/` `^` | both integers | `DOUBLE` |
  | `AND` `OR` `XOR` `EQV` `IMP` | both integers | `expr.type.5` |
  | `\` `MOD` `AND` `OR` `XOR` `EQV` `IMP` | one or both floating-point | None: an error, by `conv.num.1` |
  | comparisons | both integers | None: the two values are compared, whatever their types |
  | comparisons | one or both floating-point | As for `+` |

- `expr.type.3` For two integers the computing type is `_UNSIGNED _INTEGER64` if either operand has that type, and else
  `_INTEGER64`.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\whole.bas; crates\driver\tests\it\numbers\generated_operators.bas -->
- `expr.type.4` A number written in the program takes its type from the other operand (`type.lit.2`). So a `SINGLE` set to 2.1
  is equal to 2.1, and not to a `DOUBLE` set to 2.1.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\written.bas -->
- `expr.type.5` For two unsigned operands, the type of a bit operation is that of the wider one. A number written in the
  program that this type holds counts as one of it. With any other operands it is `_UNSIGNED _INTEGER64` if either operand
  has that type, and else `_INTEGER64`. `EQV` and `IMP` complement in this type.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\whole.bas; crates\driver\tests\it\numbers\generated_operators.bas -->
- `expr.type.6` The prefix operator `-` computes in `_INTEGER64` for an integer, and else in its operand's type. `NOT` of an
  unsigned integer has its operand's type, and `NOT` of any other integer is an `_INTEGER64`. `NOT` of a floating-point value
  is an error, by `conv.num.1`.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\whole.bas; crates\driver\tests\it\numbers\generated_operators.bas -->
- `expr.type.7` A comparison has the type `LONG`, and so have `_ANDALSO`, `_ORELSE` and `_NEGATE`. These three take each operand
  as a condition: true for any number but 0, a fraction too.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: tests\differential\ops\eq.bas; crates\driver\tests\it\numbers\bits.bas -->
- `expr.type.10` An `_OFFSET` operand is an integer like any other. With one, `^` is an error.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: verification\v21_x28_offset_power.bas; crates\driver\tests\it\numbers\generated_operators.bas -->
- `expr.type.11` A `_BIT * n` operand is the integer it holds. Where `expr.type.5` asks which operand is wider, it counts n bits.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\generated_operators.bas -->

## 7.4 Order of evaluation

### Semantics

- `expr.order.1` The left operand is evaluated before the right one.
  <!-- src: language/evaluation-order "Which parts the order applies to" -->
  <!-- test: verification\v69_a_operands.bas -->
- `expr.order.2` A variable is read in that order: if `n` is 1 and `F` sets `n` to 10 and gives 0, then
  `n + F` is 1.
  <!-- src: language/evaluation-order "Which parts the order applies to" -->
  <!-- test: verification\v69_a_operands.bas -->
- `expr.order.3` This holds for a string, an element, a member and an item too: if `s` is `"old"` and `G` sets `s` to
  `"new"` and gives `""`, then `s + G` is `"old"`. The arguments of a built-in function are evaluated in the same way.
  <!-- src: crates\driver\tests\it\source_order.rs -->
  <!-- test: crates\driver\tests\it\source_order\values.bas -->
- `expr.order.4` The right operand of `_ANDALSO` is not evaluated when the left one is 0, nor that of `_ORELSE` when
  the left one is not 0. The left one is not rounded: `0.4 _ANDALSO F` calls `F`.
  <!-- src: language/numeric-semantics "Logical operators"; language/evaluation-order "Orders the C++ already fixes stay as they are" -->
  <!-- test: tests\differential\ops\andalso.bas; tests\differential\ops\orelse.bas; crates\driver\tests\it\numbers\bits.bas -->

## 7.5 Results

### Examples

```qb64
PRINT 1 / 3         ' .3333333333333333
PRINT "ab" < "abc"  ' -1
PRINT -7 \ 2        ' -3
```

### Semantics

- `expr.val.1` `+`, `-`, `*` and `\` on integers give the true result. One that the computing type does not hold raises error 6.
  With `x` a `LONG` holding 2147483647, `x + 1` is 2147483648.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\whole.bas; crates\driver\tests\it\numbers\generated_operators.bas -->
- `expr.val.2` `\` divides and drops the fraction, so `-7 \ 2` is -3. `MOD` gives the remainder with the sign of the
  left operand, so `-7 MOD 3` is -1.
  <!-- src: language/numeric-semantics "Integer division and MOD" -->
  <!-- test: tests\differential\ops\idiv.bas; tests\differential\ops\mod.bas -->
- `expr.val.4` Wherever a rule rounds, it rounds to the nearest integer, and a half to the even one: `CLNG(2.5)` is 2
  and `CLNG(3.5)` is 4.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\builtins.bas -->
- `expr.val.5` `NOT`, `AND`, `OR`, `XOR`, `EQV` and `IMP` work on each bit of whole numbers, a negative one in two's
  complement. `a EQV b` is `NOT (a XOR b)`, and `a IMP b` is `(NOT a) OR b`.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\bits.bas; crates\driver\tests\it\numbers\generated_operators.bas -->
- `expr.val.6` A comparison, `_ANDALSO` and `_ORELSE` give -1 for true and 0 for false. `_NEGATE` gives -1 for 0, and
  0 for any other value, .4 among them.
  <!-- src: language/numeric-semantics "Comparisons"; crates\sema\src\check\numbers.rs -->
  <!-- test: tests\differential\ops\eq.bas; crates\driver\tests\it\numbers\bits.bas -->
- `expr.val.7` Strings compare byte by byte. A string that starts a longer one is the smaller.
  <!-- src: language/numeric-semantics "Comparisons" -->
  <!-- test: tests\differential\str\compare.bas -->

### Exceptions

- `expr.val.8` A right operand of 0 raises error 11 in `\` and `MOD`. If the program goes on, the result is 0.
  <!-- src: language/numeric-semantics "Integer division and MOD" -->
  <!-- test: verification\v02b_idiv_zero.bas; verification\v17_g_mod_zero.bas -->
- `expr.val.9` The smallest `_INTEGER64` divided by -1 raises error 6 with `\`, and gives 0 with `MOD`.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\whole.bas -->
- `expr.val.10` `^` with a negative left operand and a right one that is not whole raises error 5. So does 0 to a
  negative power.
  <!-- src: language/numeric-semantics "Power" -->
  <!-- test: crates\driver\tests\it\numbers\power.bas -->
- `expr.val.3` `/` by 0 raises error 11. If the program goes on, the result is 0.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\finite.bas -->
- `expr.val.11` A floating-point result that is infinite or no number raises error 6 where it is stored, printed, compared,
  passed as an argument, used as a condition or turned into text. An operator computes on with it: `1 / (d * 10)` is 0 with `d` at
  1D+308.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\finite.bas -->

### Not fixed

- `expr.val.12` The text that `PRINT` writes for an infinity or a NaN that a variable holds, as one read from a file, is
  implementation-defined.
  <!-- src: language/numeric-semantics "Printing numbers" -->
  <!-- test: none -->

### Remarks

The rules marked open describe what the compiler does today; their questions, Q1 to Q10, are in
`docs\studies\67-language-specification.md` §7.
