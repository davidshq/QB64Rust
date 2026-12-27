# language/numeric-semantics Specification

## Purpose
The numeric rules of the language as QB64Rust implements them: how literals are typed, in which width arithmetic
is computed, what happens on overflow, how floating-point values become integers. The reference is the observed
behaviour of `qb64pe.exe` 4.7.0 (`16f629784e`) in its **default** build; each intentional difference is listed in
`DIVERGENCES-QB64PE.md`. Every scenario is a measured example and is pinned by a test.

## Requirements

### Requirement: Integer literal typing
An integer literal without a type suffix SHALL have the smallest of INTEGER, LONG and `_INTEGER64` that holds its
value. Two exceptions, as in the old compiler: `-2147483648` SHALL be `_INTEGER64`, not LONG; and a literal
without a minus above 9223372036854775807, up to 18446744073709551615, SHALL be `_UNSIGNED _INTEGER64`, as if
written with `~&&` (`qb64pe.bas` adds that suffix).

A decimal literal with the suffix of an integer type (`%`, `&`, `&&`, `%%`, `~%%`, `~%`, `~&`, `~&&`, and the
`_BIT` suffixes `` ` ``, `` `n ``, `` ~` ``, `` ~`n ``) SHALL be believed to have the suffix's type, in range or not,
but SHALL hold its value as written, as the old compiler emits it (its digits, with a unary minus directly before
it as part of it, `ll` added for a signed type wider than 32 bits, `&&` and `` `n `` with n above 32, and `ull`
for an unsigned one, `~&&` and `` ~`n `` with n above 32), in the type C++ gives that text: an `ull` literal in an
unsigned 64-bit integer (`-1~&&` and `` -1~`40 `` hold 2^64-1); an `ll` literal in a signed 64-bit one (`2147483647&& + 1` is
2147483648, where `2147483647& + 1` wraps to -2147483648); any other in a signed 32-bit one if the value fits,
else a signed 64-bit one; and beyond the signed 64-bit range in an unsigned 64-bit one. The held value
SHALL be converted to the believed type only where the old compiler's generated code casts to it: by `PRINT` and
`STR$`, and by a built-in whose result keeps its argument's type (`ABS`). Everywhere else (a store, an argument, an
operator, a comparison, a `CASE` item, a `FOR` limit, a condition, an array bound) the held value SHALL be used,
converted only to that place's own type: `PRINT 300~%%` and `PRINT (300~%%)` print 44, while `300~%% + 0` is 300,
`l& = 300~%%` stores 300, `-1~& < 0` is true and `4294967295~& + 1` is 4294967296. `HEX$`, `OCT$` and `_BIN$`
SHALL see the held value, with the believed type's width for a negative one (`HEX$(300~%%)` is `12C`,
`HEX$(-1~%%)` `FF`), except a believed 64-bit type, which keeps `builtin-functions`' rule for a 64-bit argument
that is not a place, as the old compiler (`HEX$(-1~&&)` is `""`, `HEX$(-2~&&)` `FFFE`). A `_BIT` type is printed as `_INTEGER64`, so a `_BIT`-suffixed literal is never converted
(`` PRINT 9`3 `` prints 9). (`DECISIONS.md`, 2026-10-08: as QB64pe; `verification\v21_a_literals`,
`v21_f_literal_uses`.)

An `&H`, `&O` or `&B` literal with an integer suffix SHALL hold its bits read with the type's signedness when they
fit the type's width (`&HFF%%` is -1 everywhere); an unsigned one wider than its type SHALL hold its whole value
(`&H1FF~%%` prints 255, `&H1FF~%% + 0` is 511), and a signed one wider than its type SHALL be a compile error
("Overflow", as the old compiler; `verification\v21_f_radix`, `v21_x37`–`x41`). A literal beyond 64 bits SHALL be a
compile error (the old compiler's C++ build fails). `%&` and `~%&` after a number, and a suffix of an integer type
on a number with a decimal point or an exponent, SHALL be compile errors, as in the old compiler.

#### Scenario: Small literal is INTEGER
- **WHEN** a program prints `-3`
- **THEN** the value is typed INTEGER and prints as `-3 `

#### Scenario: Literal beyond INTEGER range
- **WHEN** a program prints `40000`
- **THEN** the value is typed LONG and prints as ` 40000 `

#### Scenario: LONG's minimum is `_INTEGER64`
- **WHEN** a program prints `-2147483648`
- **THEN** the value is typed `_INTEGER64` and prints as `-2147483648 `

#### Scenario: Literal above the _INTEGER64 range
- **WHEN** a program prints `18446744073709551615`, `18446744073709551614 + 1` and `9223372036854775808 / 2`,
  and stores `18446744073709551615` into a `~&&`, an `&&` and a `DOUBLE` variable
- **THEN** it prints ` 18446744073709551615 `, `-1 ` (the sum takes the type an operation of `~&&` and INTEGER
  has, as `18446744073709551614~&& + 1` does) and ` 4.611686018427388D+18 `, and the variables hold
  18446744073709551615, -1 and 1.844674407370955D+19, as recorded (`verification\v22_b_print`, `v25_signs`,
  `v54_b_unsigned_literals`)

#### Scenario: Literal beyond 64 bits
- **WHEN** a program contains `PRINT 18446744073709551616`
- **THEN** it is a compile error

#### Scenario: Unsigned literal
- **WHEN** a program prints `4294967295~&` and `255~%%`
- **THEN** it prints ` 4294967295 ` and ` 255 `

#### Scenario: Hexadecimal literal read with the type's signedness
- **WHEN** a program prints `&HFF%%` and `&HFF%% + 0`
- **THEN** it prints `-1 ` both times

#### Scenario: Suffixed literal out of range
- **WHEN** a program prints `300~%%; -1~&; 40000%; 300~%% + 0; -1~& + 0` and then runs `l& = 300~%%: PRINT l&`
- **THEN** it prints ` 44  4294967295 -25536  300 -1 ` and ` 300 `

#### Scenario: Suffixed literal held as written in an operation
- **WHEN** a program prints `4294967295~& + 1; -1~&& + 0; -1~&& > 0; 255~%% = -1%%`
- **THEN** it prints ` 4294967296 -1 -1  0 `

#### Scenario: Bit literal
- **WHEN** a program prints ``1`; 9`3; 9`3 + 0; HEX$(-1`5)``
- **THEN** it prints ` 1  9  9 FF`

#### Scenario: Wide radix literal
- **WHEN** a program prints `&H1FF~%%; &H1FF~%% + 0`
- **THEN** it prints ` 255  511 `

#### Scenario: Signed radix literal wider than its type
- **WHEN** a program contains `PRINT &H1FF%%`
- **THEN** it is a compile error

### Requirement: Float literal typing
A floating-point literal without a suffix SHALL be SINGLE if it has at most 7 significant digits and is in SINGLE
range, DOUBLE if it has at most 16, and `_FLOAT` otherwise; `!`, `#`, `##` and the exponent letters `E`, `D`, `F`
SHALL force SINGLE, DOUBLE and `_FLOAT`. A SINGLE literal's value SHALL be the nearest DOUBLE to its decimal text
(not the nearest SINGLE widened), as in the old compiler.

#### Scenario: Literal printed with its type's format
- **WHEN** a program prints `1.5E2`, `2.5` and `.5`
- **THEN** the output matches the old compiler's (`134_float_literal`)

#### Scenario: SINGLE literal stored in a DOUBLE
- **WHEN** a program executes `d# = 0.1!: PRINT d#`
- **THEN** it prints the DOUBLE 0.1 (` .1 `), not the widened SINGLE

### Requirement: Integer arithmetic width
`+`, `-` and `*` on integer operands SHALL be computed in 32 bits when both operands are at most 32 bits wide, and
in 64 bits when either is `_INTEGER64`. The result SHALL wrap in two's complement on overflow; no error is raised.
The same SHALL hold in constant folding.

#### Scenario: INTEGER sum exceeds INTEGER range
- **WHEN** a program executes `i% = 32767: PRINT i% + 1`
- **THEN** it prints ` 32768 ` (computed in 32 bits)

#### Scenario: LONG overflow wraps
- **WHEN** a program executes `x& = 2147483647: PRINT x& + 1`
- **THEN** it prints `-2147483648 ` (and `x& + 1 > x&` is false once comparisons exist: `v11_wrap_o2`)

#### Scenario: Literal overflow wraps in folding
- **WHEN** a program prints `2147483647 * 2`
- **THEN** it prints `-2 `

#### Scenario: _INTEGER64 overflow wraps
- **WHEN** a program executes `x&& = 9223372036854775807: PRINT x&& + 1`
- **THEN** it prints `-9223372036854775808 `

### Requirement: Division
`/` SHALL produce a floating-point result. When both operands are integers it SHALL be computed in `_FLOAT`
(extended precision) and printed with DOUBLE's 16 significant digits. When an operand is SINGLE or DOUBLE, the
result SHALL have the wider float type of the float operands.

#### Scenario: Integer division prints 16 digits
- **WHEN** a program prints `1 / 3`
- **THEN** it prints ` .3333333333333333 `

#### Scenario: DOUBLE divided by integer
- **WHEN** a program executes `d# = 2.5: PRINT d# / 3`
- **THEN** the output matches the old compiler's (`s04_division`)

### Requirement: Storing into an integer variable
Assigning a floating-point value to an integer variable SHALL round half to even. For a target of 16 bits or
fewer (INTEGER, `_BYTE` and their unsigned forms), the value SHALL first be narrowed to SINGLE and then rounded;
for every wider target and for every `_BIT * n`, whatever its width, it SHALL be rounded from `_FLOAT` to a 64-bit
integer (above the `_INTEGER64` range, to the unsigned 64-bit value), as the old compiler does. After rounding, or when an integer value is wider than the
target, the value SHALL be truncated to the target width (and interpreted with the target's signedness) without
an error.

#### Scenario: Half to even
- **WHEN** a program assigns `2.5` and `3.5` to an INTEGER variable and prints it
- **THEN** it prints ` 2 ` and ` 4 `

#### Scenario: INTEGER target rounds the SINGLE value
- **WHEN** a program executes `d# = 2.5000001: x% = d#: l& = d#`
- **THEN** `x%` is 2 and `l&` is 3

#### Scenario: Unsigned and bit targets round from their own path
- **WHEN** a program executes `d# = 2.5000001: u~% = d#: b16 = d#` with `b16 AS _BIT * 16`
- **THEN** `u~%` is 2 (from SINGLE) and `b16` is 3 (from `_FLOAT`)

#### Scenario: Out-of-range store truncates
- **WHEN** a program executes `x% = 70000: PRINT x%`
- **THEN** it prints ` 4464 `

#### Scenario: Negative into unsigned
- **WHEN** a program executes `x~% = -1: u~&& = -1: PRINT x~%; u~&&`
- **THEN** it prints ` 65535  18446744073709551615 `

#### Scenario: Signed byte wraps
- **WHEN** a program executes `b%% = 200: PRINT b%%`
- **THEN** it prints `-56 `

#### Scenario: Every conversion
- **WHEN** the differential store programs (every type stored into every type) are built and run
- **THEN** every line of their output equals the old compiler's recorded output

### Requirement: Printing numbers
`PRINT` of a numeric item SHALL output `STR$` of the value in the type it was computed in, followed by one space.
`STR$` formatting itself is libqb's and is not respecified here.

#### Scenario: Items separated by semicolons
- **WHEN** a program executes `PRINT "["; 5; -3; 1.5; "]"`
- **THEN** it prints `[ 5 -3  1.5 ]`

### Requirement: NOT after a PRINT item
In `PRINT` and `LPRINT`, a `NOT` that follows an item with no separator SHALL start the next item, as if a `;` stood
before it (`DIVERGENCES-QB64PE.md` D-119). In `PRINT #`, after `USING`, inside parentheses and in every other
statement, a `NOT` after an operand SHALL be a compile error that is not "not supported yet".

#### Scenario: Two items
- **WHEN** `PRINT 15 NOT 7` runs (`verification\v101_a1_print_not`)
- **THEN** it prints ` 15 -8 `, and the formatter writes the line as `Print 15; Not 7`

#### Scenario: Where a separator is needed
- **WHEN** a program has `PRINT #1, 15 NOT 7`, `PRINT USING "###"; 15 NOT 7` or `PRINT ABS(15 NOT 7)`
- **THEN** each is a compile error, as in the old compiler (`verification\v101_x1` to `x3`)

### Requirement: Comparisons
`=`, `<>`, `<`, `>`, `<=`, `>=` SHALL give -1 when true and 0 when false, typed LONG. Two strings SHALL compare
byte by byte; a string with a number SHALL be a compile error. When both operands are floating point, both SHALL
be compared at the narrower of their two float types (so a SINGLE variable equals the literal it was set from).

#### Scenario: Numbers and strings
- **WHEN** `PRINT 3 > 2; 2 > 3; "a" < "b"` runs
- **THEN** it prints `-1  0 -1 `

#### Scenario: SINGLE against a literal
- **WHEN** `a! = 2.1: PRINT a! = 2.1; 2.1 = a!` runs
- **THEN** it prints `-1 -1 `

### Requirement: Logical operators
`NOT`, `AND`, `OR`, `XOR`, `EQV` and `IMP` SHALL work bit by bit on integers, in 32 bits for INTEGER and LONG
operands and in 64 bits with an `_INTEGER64`; a floating-point operand SHALL first be rounded half to even to a
64-bit integer. `_ANDALSO` and `_ORELSE` SHALL give -1 or 0 and SHALL NOT evaluate their right operand when the
left one decides the result. `_NEGATE` SHALL give -1 for 0 and 0 otherwise. The operands of `_ANDALSO`, `_ORELSE`
and `_NEGATE` SHALL be rounded like those of the other logical operators. A string operand SHALL be a compile
error. `IMP`, like every other binary operator, SHALL be left-associative: `a IMP b IMP c` SHALL compute
`(a IMP b) IMP c` (the old compiler computes `a OR b OR c`, `DIVERGENCES-QB64PE.md` D-005).

#### Scenario: Short-circuit operands are rounded
- **WHEN** `PRINT 0.4 _ANDALSO 1; _NEGATE 0.4` runs
- **THEN** it prints ` 0 -1 `

#### Scenario: Float operands are rounded
- **WHEN** `PRINT 1.5 AND 3; 2.5 OR 0; NOT 1.5; 5 XOR 3; 5 EQV 3; 5 IMP 3` runs
- **THEN** it prints ` 2  2 -3  6 -7 -5 `

#### Scenario: Short-circuit operators
- **WHEN** `PRINT 1 _ANDALSO 2; 0 _ORELSE 0; _NEGATE 0; _NEGATE 5` runs
- **THEN** it prints `-1  0 -1  0 `

#### Scenario: IMP chain
- **WHEN** `PRINT 5 IMP 3 IMP 0` runs
- **THEN** it prints ` 4 ` (`5 IMP 3` is -5, `-5 IMP 0` is 4; the old compiler prints ` 7 `)

### Requirement: Integer division and MOD
`\` and `MOD` SHALL round floating-point operands half to even to integers first, then divide truncating toward
zero; `MOD` SHALL give the remainder with the sign of the dividend. A divisor of 0 SHALL raise error 11, which is
trappable as other run-time errors are, the result being 0 (`studies\39` row 12; a `DIVERGENCES-QB64PE.md` row; as
QuickBASIC 4.5, `DIVERGENCES-QB45.md` Q-003). The smallest value of a signed type divided by -1 SHALL raise
error 6 (Overflow, trappable) with `\` and SHALL give 0 with `MOD` (the old compiler's program crashes,
`DIVERGENCES-QB64PE.md` D-006).

#### Scenario: Signs and rounding
- **WHEN** `PRINT 7 \ 2; -7 \ 2; 7.5 \ 2; -7 MOD 3; 7.5 MOD 2` runs
- **THEN** it prints ` 3 -3  4 -1  0 `

#### Scenario: Smallest LONG divided by -1
- **WHEN** `x& = -2147483648: m& = -1` and, under an `ON ERROR` handler that prints `ERR` and resumes next,
  `PRINT x& \ m&` and then `PRINT x& MOD m&` run
- **THEN** the handler prints 6 for the first, and the second prints ` 0 `

#### Scenario: Division by zero trapped
- **WHEN** `z% = 0` and, under an `ON ERROR` handler that prints `ERR` and resumes next, `x% = 7 \ z%: PRINT x%`
  and `y% = 7 MOD z%` run
- **THEN** the handler prints 11 for each, and the program goes on to its end

#### Scenario: Division by zero with no handler
- **WHEN** `z% = 0: x% = 7 \ z%` runs with no handler and `QB64PE_NOPROMPT=y`
- **THEN** the program ends with libqb's message for error 11, "Division by zero"

### Requirement: Power
`^` SHALL be left-associative at run time and computed in extended precision; its result SHALL be typed as the old
compiler types it (an INTEGER operand counts as SINGLE, a LONG as DOUBLE, an `_INTEGER64` as `_FLOAT`; the widest
wins). A negative base with a non-integer exponent SHALL raise error 5.

#### Scenario: Associativity and typing
- **WHEN** `PRINT 2 ^ 3 ^ 2; 2 ^ 0.5` runs
- **THEN** it prints ` 64  1.414214 `

### Requirement: Numeric types
The numeric types SHALL be INTEGER, LONG, `_INTEGER64`, SINGLE, DOUBLE, `_FLOAT`, `_BYTE`, `_OFFSET`, `_BIT` and
`_BIT * n` (n a number literal from 1 to 64), and the `_UNSIGNED` form of each integer type, with QB64pe's
`AS` names and type suffixes (`%%`, `~%%`, `~%`, `~&`, `~&&`, `%&`, `~%&`, `` ` ``, `` `n ``, `` ~` ``,
`` ~`n ``). Each SHALL hold the values of its width and signedness. `_OFFSET` is as wide as a pointer of the
target: 64 bits on Windows and Linux, 32 bits on the wasm target (`compiler/wasm-target`). A name with each
suffix SHALL be a variable of its own. As in the old compiler: `_UNSIGNED` before `STRING` SHALL be ignored in a
declaration (on a parameter it is an error, `language/procedures`);
`_UNSIGNED` before a floating-point type, `AS _UNSIGNED` alone, a `_BIT` width of 0, above 64 or not a number
literal, a suffix and an `AS` clause on one name, and `LEN` of a `_BIT` variable SHALL be compile errors. A
`_BIT` value SHALL be printed as an `_INTEGER64` (an `_UNSIGNED _BIT * 64` above 2^63 prints negative, as in the old
compiler). `_MEM` is a type of its own (`language/mem-blocks`).

#### Scenario: Unsigned byte
- **WHEN** `DIM b AS _UNSIGNED _BYTE: b = 255: PRINT b; LEN(b)` runs
- **THEN** it prints ` 255  1 `

#### Scenario: Suffix names the type
- **WHEN** `x~% = 65535: PRINT x~%` runs
- **THEN** it prints ` 65535 `

#### Scenario: One name, two suffixes
- **WHEN** `n%% = 1: n~%% = 2: PRINT n%%; n~%%` runs
- **THEN** it prints ` 1  2 `

#### Scenario: Unsigned 64-bit bit field read as _INTEGER64
- **WHEN** `DIM u AS _UNSIGNED _BIT * 64: u = -1: PRINT u` runs
- **THEN** it prints `-1 `

#### Scenario: LEN of a bit field
- **WHEN** `DIM t AS _BIT * 4: PRINT LEN(t)` is compiled
- **THEN** it is a compile error

#### Scenario: _MEM
- **WHEN** a program has `DIM m AS _MEM`
- **THEN** it compiles, and `LEN(m)` is 56 on Windows and Linux, as with the old compiler, and 40 on the wasm
  target

### Requirement: Arithmetic with unsigned, narrow and bit operands
An operation on integer operands SHALL be computed in the type C++ gives the old compiler's generated expression
(operands narrower than 32 bits widened to a 32-bit signed integer, then C++'s usual arithmetic conversions on the
operands' storage types), and its result SHALL be printed as the old compiler believes it: `_INTEGER64` unless both
operands are unsigned and one of them is 64 bits wide (a `_BIT * n` counted as n bits), then `_UNSIGNED
_INTEGER64`; a unary operator sees its operand as both operands (`-u~&&` is believed unsigned). Comparisons SHALL
compare in that computed type. `EQV` and `IMP` SHALL complement the left operand in its own (widened) type before
the conversions, as the old compiler's `~a^b` and `~a|b` do (`u~& EQV q&&` zero-extends the complemented 32 bits).

#### Scenario: Unsigned belief needs a 64-bit operand
- **WHEN** `u~& = 4000000000: v~&& = 1: PRINT u~& * 2; u~& + v~&&; -v~&&` runs
- **THEN** it prints ` 3705032704  4000000001  18446744073709551615 `

#### Scenario: EQV complements the left operand in its own width
- **WHEN** `u~& = 4294967295: q&& = 0: PRINT u~& EQV q&&` runs
- **THEN** it prints ` 0 `

#### Scenario: Narrow operands are widened
- **WHEN** `b~%% = 255: x~% = 65535: PRINT b~%% + 1; x~% * 2` runs
- **THEN** it prints ` 256  131070 `

#### Scenario: Every operator and type pair
- **WHEN** the differential programs for each operator (`testing/differential-tests`) are built and run
- **THEN** every line of their output equals the old compiler's recorded output

### Requirement: _OFFSET operands
When an operand is an `_OFFSET`, `+`, `-`, `\`, `MOD` and the bit-wise operators SHALL compute on integers; `*`
with a floating-point operand and `/` SHALL compute in `_FLOAT` and round half to even to an integer; the result
SHALL be an `_OFFSET`, unsigned unless an `_OFFSET` operand is signed. Comparisons SHALL be as for other integers.
`^` with an `_OFFSET` operand SHALL be a compile error.

#### Scenario: Power of an offset
- **WHEN** `DIM o AS _OFFSET: PRINT o ^ 2` is compiled
- **THEN** it is a compile error

#### Scenario: Division keeps the type
- **WHEN** `DIM o AS _UNSIGNED _OFFSET: o = 7: PRINT o / 2` runs
- **THEN** the output equals the old compiler's (an integer, rounded half to even)

### Requirement: _BIT stores
A store into a `_BIT * n` variable SHALL keep the value's low `n` bits; for a signed `_BIT * n` the result SHALL
then be sign-extended from bit `n - 1`. A `_BIT * n` scalar SHALL have storage of its own (4 bytes for n up to 32, 8
bytes above), so that two scalars never share bytes (`DIVERGENCES-QB64PE.md` D-009). A `_BIT` array SHALL be reported "not
supported yet". In arithmetic and comparisons a `_BIT * n` of up to 32 bits SHALL count as its 32-bit storage
type (signed or unsigned), as in the old compiler.

#### Scenario: Unsigned bit field in arithmetic
- **WHEN** `DIM u AS _UNSIGNED _BIT * 3: u = 7: PRINT u * 1000000000; u > -1` runs
- **THEN** it prints ` 2705032704  0 ` (computed in 32-bit unsigned, as the old compiler)

#### Scenario: Signed bit field
- **WHEN** `DIM b AS _BIT * 3: b = 5: PRINT b` runs
- **THEN** it prints `-3 `

#### Scenario: Unsigned bit field
- **WHEN** `DIM u AS _UNSIGNED _BIT * 3: u = 13: PRINT u` runs
- **THEN** it prints ` 5 `

#### Scenario: Single bit
- **WHEN** `DIM t AS _BIT: t = 1: PRINT t` runs
- **THEN** it prints `-1 `

#### Scenario: Wide bit fields do not overlap
- **WHEN** `DIM a AS _BIT * 33, b AS _BIT * 33: a = 5: b = -1: PRINT a` runs
- **THEN** it prints ` 5 ` (the old compiler prints ` 4294967295 `)
