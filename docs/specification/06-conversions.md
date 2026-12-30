# 6. Conversions

A conversion makes a value of one type into a value of another. Most are made without being written: where a value is
stored, passed as an argument, used as an index or given back by a FUNCTION. This chapter says what each conversion
gives. In which type an operator computes is in chapter 7.

## 6.1 Where a value is converted

### Semantics

- `conv.where.1` A value is converted to the type of the place it is stored in: the target of an assignment, a parameter
  without `BYREF`, a FUNCTION's result, an item of a list, a key or a value of a map, the counter of a `FOR`.
  <!-- src: language/numeric-semantics "Storing into an integer variable"; language/procedures "Arguments are copies where PARAMS is on"; language/procedures "RETURN with a value in a FUNCTION" -->
  <!-- test: tests\corpus\slice\s22_store_rules; verification\v97_a1_copies; verification\v96_a1_return_value -->
- `conv.where.2` An index of an array or a list, a bound and the dimension of `LBOUND` and `UBOUND` are converted to
  `_INTEGER64`, by the rules of section 6.2.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: tests\corpus\slice\s20_arrays; verification\v85_d2_list_items; tests\frontend\next_fractions_errors -->
- `conv.where.3` A number is converted to any other numeric type, but a floating-point value to no integer type (`conv.num.1`). Every
  other conversion between two types is an error: between a string and a number, between an enum and anything else,
  between two record types, between two list or map types.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: verification\v17_g_err_string_number; tests\frontend\enum_refuse_number_errors; tests\frontend\coll_value_errors; tests\frontend\next_fractions_errors -->

### Remarks

`VAL` makes a number of a string, and `STR$`, `_TOSTR$` and an interpolated string make text of a number.

## 6.2 Between numeric types

### Examples

```qb64
DIM i AS INTEGER, n AS LONG
n = 1E3             ' 1000
n = CLNG(3.5)       ' 4
n = 7 / 2           ' an error when the program is compiled
i = n * 20000       ' error 6: 80000 does not fit
i = 70000           ' an error when the program is compiled
```

### Semantics

- `conv.num.1` A value of a floating-point type is an error where an integer is needed, whatever it is when the program runs. That
  is a place of `conv.where.1` or `conv.where.2` with an integer type, an argument of a built-in that takes an integer, an
  operand of `\`, `MOD`, `AND`, `OR`, `XOR`, `EQV`, `IMP` and `NOT`, the number of `ON … GOTO` and an exit code. A number written in the program, or a constant, that is whole is
  allowed. `READ` and `INPUT` round the number they read to the nearest whole one, and a half to the even one.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: tests\frontend\next_fractions_errors; tests\frontend\next_numbers_errors; tests\frontend\next_bits_errors -->
- `conv.num.3` A whole number that the integer type does not hold raises error 6, and nothing is stored.
  `_CAST` gives the lowest bits, as many as the type has, and raises no error.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\whole.bas; crates\driver\tests\it\numbers\generated_stores.bas -->
- `conv.num.6` A number written in the program that the integer type does not hold is an error where it is stored: `i = 70000`
  with `i` an `INTEGER`. A computed one, `i = 300 * 300`, raises error 6 when it runs.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: tests\frontend\next_numbers_errors; crates\driver\tests\it\numbers\whole.bas -->
- `conv.num.7` The value of `_RGB32`, `_RGBA32`, `_HSB32` or `_HSBA32`, and a color's name that `$COLOR:32` gives, is an error
  where it is stored in a signed type of 32 bits or fewer. An `_UNSIGNED LONG` holds it.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: tests\frontend\next_numbers_errors -->
- `conv.num.4` A value stored in a floating-point type is the nearest one that the type has, and of two equally near the
  one whose last bit is 0. A value beyond the type's range raises error 6, and nothing is stored. A number written in the
  program that is beyond it is an error.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: tests\differential\store\single.bas; tests\differential\store\double.bas; crates\driver\tests\it\numbers\finite.bas; tests\frontend\next_fractions_errors -->
- `conv.num.5` `INT`, `FIX`, `_CEIL` and `_ROUND` make an `_INTEGER64` of a floating-point value, `CINT` an `INTEGER` and `CLNG` a `LONG`.
  They round once: down, towards 0, up, and the last three to the nearest whole number, a half to the even one. A result that
  the type does not hold raises error 6.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\builtins.bas -->

## 6.3 Conditions

A condition is the expression after `IF`, `ELSEIF`, `WHILE` and `UNTIL`.

### Examples

```qb64
IF .4 THEN PRINT "true"         ' true
IF .4 _ORELSE 0 THEN PRINT "true"  ' true
IF .4 OR 0 THEN PRINT "true"    ' an error: OR works on bits
```

### Semantics

- `conv.cond.1` A condition is a number. It is true when it is not 0, and is not rounded first: .4 is true.
  <!-- src: language/control-flow "IF" -->
  <!-- test: tests\corpus\slice\s13_if; tests\frontend\blocks_typed_if -->
- `conv.cond.2` A condition of any other type is an error: a string, an enum, a record, a list.
  <!-- src: language/control-flow "IF"; language/enums "What may be done with an enum value" -->
  <!-- test: verification\v17_c_err_if_string; verification\v17_c_err_while_string; tests\frontend\enum_refuse_other_errors -->

## 6.4 Enums and numbers

### Examples

```qb64
DIM h AS Hue, n AS LONG
h = Hue(6)          ' Hue.Blue
n = CLNG(h)         ' 6
PRINT h             ' Blue
```

### Semantics

- `conv.enum.1` `CLNG` gives an enum value's number. No other function takes one as a number.
  <!-- src: language/enums "From an enum value to a number" -->
  <!-- test: tests\frontend\enum_conversion_errors; verification\v81_e1_enum_values_names -->
- `conv.enum.2` An enum's name with a number in parentheses gives the member with that value. The number has an integer
  type: a floating-point one is an error. `ENUMVALID(Hue, n)` is -1 when there is such a member, and else 0.
  <!-- src: language/enums "From a number to an enum value"; language/enums "Whether a number is a member's value" -->
  <!-- test: verification\v81_e1_enum_values_names; verification\v81_e3_conversion_errors -->
- `conv.enum.3` `PRINT` writes a member's name, without the enum's. `ENUMNAME$(h)` gives it as a string, and
  `Hue(text)` gives the member whose name the string is, without regard to the case of letters.
  <!-- src: language/enums "PRINT shows a member's name"; language/enums "A member's name as a string, and back" -->
  <!-- test: verification\v81_e1_enum_values_names -->

### Exceptions

- `conv.enum.4` `Hue(n)` with a number that no member has, and `Hue(text)` with a string that is no member's name, raise
  error 5. With a constant in the parentheses, each is an error when compiling instead.
  <!-- src: language/enums "From a number to an enum value"; language/enums "A member's name as a string, and back" -->
  <!-- test: verification\v81_e3_conversion_errors -->

## 6.5 The text of an interpolated string

### Examples

```qb64
DIM n AS LONG = 5
PRINT $"{n} of {n * 2}"     ' 5 of 10
```

### Semantics

- `conv.text.1` An interpolated string is a `STRING`: its text, with the text of each expression's value in the place of
  its braces. A `STRING` value stands as it is. A number stands as `_TOSTR$` writes it, with no blank before it.
  <!-- src: language/string-interpolation "An interpolated string"; language/string-interpolation "The text of a value in an interpolated string" -->
  <!-- test: verification\v95_a1_interp_values -->
- `conv.text.2` An enum's value stands as `PRINT` writes it: its member's name. A value of any other type in braces is
  an error: a record, a list, a map.
  <!-- src: language/string-interpolation "The text of a value in an interpolated string" -->
  <!-- test: verification\v95_d1_interp_enum; tests\frontend\interpolation_errors; crates\driver\tests\it\numbers\features.bas -->
- `conv.text.3` The expressions are evaluated from left to right, and each value's text is taken before the next
  expression is evaluated.
  <!-- src: language/string-interpolation "An interpolated string is a value" -->
  <!-- test: verification\v95_c1_interp_copies -->

### Remarks

Enums and interpolated strings are new in `next`. Numbers are converted as in the edition `qb64pe`.
