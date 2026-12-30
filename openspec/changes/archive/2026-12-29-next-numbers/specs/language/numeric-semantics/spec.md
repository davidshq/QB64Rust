## ADDED Requirements

### Requirement: Where the rules on numbers of the edition next hold
The requirements of this file whose names end in "in the edition next" SHALL hold in every file of a program of `next`,
in place of what the other requirements say about the same thing. A standard module's file SHALL be one of them. They
SHALL NOT hold in QB64pe's own files that the compiler adds to a program. In the edition `qb64pe` nothing SHALL change.

#### Scenario: The edition qb64pe
- **WHEN** a program of the edition `qb64pe` runs `n& = 100000: PRINT n& * n&; &HFFFF; 7 / 0`
- **THEN** it prints what it printed before this change

#### Scenario: A file of QB64pe's
- **WHEN** a program of `next` holds `$COLOR:32` and `PSET (1, 1), Red`
- **THEN** it compiles, and the pixel is red

#### Scenario: A standard module
- **WHEN** a program of `next` with UTF-8 strings imports `Text` and runs `PRINT LEN(Text.Char$(128512))`
- **THEN** it prints ` 4 `, and no error is raised

### Requirement: Whole numbers compute in 64 bits in the edition next
`+`, `-`, `*`, `\` and `MOD` on whole numbers SHALL compute in `_INTEGER64`, whatever the operands' types, and a unary `-`
too. A result that `_INTEGER64` does not hold SHALL raise error 6. With an `_UNSIGNED _INTEGER64` operand of a binary
operator the result SHALL be the true one when `_UNSIGNED _INTEGER64` holds it, and error 6 when not. A `_BIT * n` SHALL
count as the whole number it holds.

#### Scenario: Milliseconds of 30 days
- **WHEN** `days` is an `INTEGER` of 30 and `PRINT days * 24 * 60 * 60 * 1000` runs
- **THEN** it prints ` 2592000000 `

#### Scenario: Beyond 64 bits
- **WHEN** `q` is an `_INTEGER64` of 9223372036854775807 and `PRINT q + 1` runs in a `TRY` part
- **THEN** nothing is printed, and `ERR` is 6 in the `CATCH` part

#### Scenario: The smallest value divided by -1
- **WHEN** `q` is -9223372036854775808 and `m` is -1, and `PRINT q MOD m` and then `PRINT q \ m` run
- **THEN** the first prints ` 0 `, and the second raises error 6

#### Scenario: Signed with unsigned
- **WHEN** `n` is a `LONG` of -2 and `u` an `_UNSIGNED LONG` of 1, and `PRINT n + u; -u` runs
- **THEN** it prints `-1 -1 `

#### Scenario: An unsigned 64-bit operand
- **WHEN** `v` is an `_UNSIGNED _INTEGER64` of 5, and `PRINT v - 3` and then `PRINT v - 6` run
- **THEN** the first prints ` 2 `, and the second raises error 6

### Requirement: Storing a whole number in the edition next
A whole number SHALL be stored only when the target's type holds it. Any other SHALL raise error 6, and the statement
SHALL store nothing. This SHALL hold for an assignment, an argument, a FUNCTION's result, an item, a key, a member,
`_MEMPUT … AS`, `READ` and the byte that `ASC(s, n) = …` sets. `_CAST` SHALL keep giving the low bits.

#### Scenario: Too large for a LONG
- **WHEN** `n` is a `LONG` of 100000 and `n = n * n` runs in a `TRY` part
- **THEN** `ERR` is 6 in the `CATCH` part, and `n` is still 100000

#### Scenario: Negative into unsigned
- **WHEN** `x` is a `LONG` of -1, `b` an `_UNSIGNED _BYTE`, and `b = x` runs
- **THEN** it raises error 6

#### Scenario: An argument
- **WHEN** `SUB Show (i AS INTEGER)` is called with `Show(n)`, `n` a `LONG` of 70000
- **THEN** the call raises error 6, and the SUB does not run

#### Scenario: A hash that wraps
- **WHEN** `h` is an `_UNSIGNED LONG`, `k` an `_INTEGER64` of 2166136261, and `h = (k * 16777619) AND &HFFFFFFFF` runs
- **THEN** `h` is 84696351

#### Scenario: The low bits
- **WHEN** `u` is an `_UNSIGNED LONG` of 4294901760, `c` a `LONG`, and `c = _CAST(LONG, u)` runs
- **THEN** `c` is -65536

### Requirement: Whole numbers compare by value in the edition next
A comparison of two whole numbers SHALL compare their values, whatever their types.

#### Scenario: Negative against unsigned
- **WHEN** `n` is a `LONG` of -2, `u` an `_UNSIGNED LONG` of 1, `v` an `_UNSIGNED _INTEGER64` of 1, and
  `PRINT n < u; n < v; v > n` runs
- **THEN** it prints `-1 -1 -1 `

### Requirement: One type for each value in the edition next
An operator SHALL compute in the type that its result has, and print in it. With a fraction among the operands that is
`SINGLE` for two `SINGLE`s, `_FLOAT` when one is a `_FLOAT`, and else `DOUBLE`. `/` and `^` on two whole numbers SHALL
give a `DOUBLE`. A comparison SHALL compute in the same type. `^` with an `_OFFSET` SHALL be a compile error, and an
`_OFFSET` SHALL otherwise be a whole number.

#### Scenario: A whole number and a SINGLE
- **WHEN** `n` is a `LONG` of 16777217, `z` a `SINGLE` of 0, and `PRINT n + z` runs
- **THEN** it prints ` 16777217 `

#### Scenario: One root, twice
- **WHEN** `i` is an `INTEGER` of 2 and `PRINT i ^ .5; (i + 0) ^ .5` runs
- **THEN** it prints ` 1.414213562373095  1.414213562373095 `

#### Scenario: Two variables of two types
- **WHEN** `s` is a `SINGLE` set to 2.1, `d` a `DOUBLE` set to 2.10000001, and `PRINT s = d` runs
- **THEN** it prints ` 0 `

#### Scenario: Two SINGLEs
- **WHEN** `price` and `rate` are `SINGLE`s of 19.99 and 3, and `PRINT price * rate` runs
- **THEN** it prints ` 59.97 `

### Requirement: Written numbers in the edition next
A written number without a suffix or a letter `D` or `F` SHALL take its type from the other operand, or from the place it
is stored in: `SINGLE` beside a `SINGLE`, `_FLOAT` beside a `_FLOAT`. A whole one that a `SINGLE` cannot hold exactly, and
one beyond its range, SHALL be a `DOUBLE` there. Anywhere else a written number with a fraction SHALL be a `DOUBLE`. A `-`
before it, parentheses around it and the name of a `CONST` without a type SHALL count as the number.

#### Scenario: A SINGLE and the number it was set to
- **WHEN** `s` is a `SINGLE`, and `s = 2.1: PRINT s = 2.1; 2.1 = s; s * 3` runs
- **THEN** it prints `-1 -1  6.3 `

#### Scenario: A constant
- **WHEN** `CONST rate = .3`, and `s = rate: PRINT s = rate` runs with `s` a `SINGLE`
- **THEN** it prints `-1 `

#### Scenario: A whole number that a SINGLE cannot hold
- **WHEN** `z` is a `SINGLE` of 0 and `PRINT z + 16777217` runs
- **THEN** it prints ` 16777217 `

#### Scenario: A _FLOAT
- **WHEN** `f` is a `_FLOAT` and `f = 0.1` runs
- **THEN** `f` holds the `_FLOAT` nearest to .1

#### Scenario: Two computed fractions
- **WHEN** `x` and `y` are `DOUBLE`s of .1 and .2, and `PRINT x + y = .3` runs
- **THEN** it prints ` 0 `

### Requirement: Written numbers in other bases in the edition next
A number written with `&H`, `&O` or `&B` SHALL be the whole number its digits say, never a negative one,
also in a `CONST`, as an enum member's value and as the length of a `STRING * n`.

#### Scenario: Sixteen bits set
- **WHEN** `PRINT &HFFFF; &HFFFF = 65535; -&HFF` runs
- **THEN** it prints ` 65535 -1 -255 `

#### Scenario: A mask with a name
- **WHEN** `CONST mask = &HFFFF, white = &HFFFFFFFF`, `n` is a `LONG` of 70000, `u` an `_UNSIGNED LONG`, and `u = white: PRINT u; n AND
  mask` runs
- **THEN** it prints ` 4294967295  4464 `

#### Scenario: A mask of 32 bits
- **WHEN** `x` is a `LONG` of -1 and `PRINT x AND &HFFFFFFFF` runs
- **THEN** it prints ` 4294967295 `

### Requirement: A written number that does not fit in the edition next
A written whole number that the type of the place it is stored in does not hold SHALL be a compile error that names the
type. So SHALL a number that its own suffix's type does not hold. When an unsigned type of the same width holds it, the
error SHALL name that type.

#### Scenario: A mask into an INTEGER
- **WHEN** `i` is an `INTEGER` and a line is `i = &HFFFF`
- **THEN** the compile fails at `&HFFFF`, and the error says `AS _UNSIGNED INTEGER`

#### Scenario: A suffix that is too small
- **WHEN** a line is `PRINT 300~%%` or `PRINT &HFF%%`
- **THEN** the compile fails at the number

#### Scenario: One bit
- **WHEN** `t` is a `_BIT` and a line is `t = 1`
- **THEN** the compile fails at `1`, since a `_BIT` holds 0 and -1

#### Scenario: A computed value
- **WHEN** `i` is an `INTEGER` and `i = 300 * 300` runs, built with constant folding and without it
- **THEN** it raises error 6 when it runs, in both

### Requirement: A color in a LONG in the edition next
The value of `_RGB32`, `_RGBA32`, `_HSB32` or `_HSBA32` stored in a signed type of 32 bits or fewer SHALL be a compile error
that says `AS _UNSIGNED LONG`.

#### Scenario: Red
- **WHEN** `c` is a `LONG` and a line is `c = _RGB32(255, 0, 0)`
- **THEN** the compile fails at `_RGB32`, and the error says to declare `c` `AS _UNSIGNED LONG`

#### Scenario: A color's name
- **WHEN** a program with `$COLOR:32` holds `c = Red`
- **THEN** the compile fails at `Red`, and the error says `AS _UNSIGNED LONG`

#### Scenario: Red read back
- **WHEN** `c` is an `_UNSIGNED LONG`, and in a 32-bit screen `c = _RGB32(255, 0, 0): PSET (1, 1), c: PRINT POINT(1, 1) = c`
  runs
- **THEN** it prints `-1 `

### Requirement: A fraction for a whole number in the edition next
A value of a floating-point type where a whole number is needed SHALL be a compile error: in a store, an argument, a
FUNCTION's result, an index, a bound, the operands of `\` and `MOD`, and the number of `ON … GOTO`. It SHALL hold whatever the
value is when the program runs. A written number that is whole SHALL be allowed, `1E3` and a `CONST` of 4 / 2 among them.

#### Scenario: An average
- **WHEN** `avg`, `sum` and `n` are `LONG`s and a line is `avg = sum / n`
- **THEN** the compile fails at `sum / n`, and the error says: `avg` holds whole numbers and this may be a fraction:
  declare it `AS DOUBLE`, divide with `\`, or write `CLNG(…)`, `INT(…)` or `FIX(…)`

#### Scenario: Text to a number
- **WHEN** a line is `n = VAL(s)`
- **THEN** the compile fails at `VAL(s)`, and the error says that `CLNG(…)` rounds and that `VAL(s, LONG)` drops the fraction

#### Scenario: An index
- **WHEN** a line is `PRINT a(n / 2)`
- **THEN** the compile fails at `n / 2`, and the error names `\`

#### Scenario: A compound assignment
- **WHEN** `k` is a `LONG` and a line is `k *= 1.5`
- **THEN** the compile fails at that line

#### Scenario: A written whole number
- **WHEN** `n` is a `LONG` and `n = 1E3: PRINT n` runs
- **THEN** it prints ` 1000 `

#### Scenario: A power
- **WHEN** `n` is a `LONG` and a line is `n = 2 ^ 10`
- **THEN** the compile fails at `2 ^ 10`, and the error names `CLNG(…)`

### Requirement: Bits of whole numbers in the edition next
`AND`, `OR`, `XOR`, `NOT`, `EQV` and `IMP` SHALL work on the bits of whole numbers, a negative one in two's complement. An operand
that may be a fraction SHALL be a compile error that says to compare, as in `IF d <> 0 OR`; for a `^` of whole numbers it
SHALL name `_SHL(1, n)`.

#### Scenario: A fraction
- **WHEN** `d` is a `DOUBLE` and a line is `IF d OR ready THEN`
- **THEN** the compile fails at `d`, and the error says `d <> 0`

#### Scenario: A power as a mask
- **WHEN** a line is `IF flags AND 2 ^ k THEN`
- **THEN** the compile fails at `2 ^ k`, and the error says `_SHL(1, k)`

#### Scenario: A fraction alone as a condition
- **WHEN** `d` is .4 and `IF d THEN PRINT "yes"` runs
- **THEN** it prints `yes`

### Requirement: The type of a bit operation in the edition next
With two unsigned operands the result SHALL have the wider one's type, and a written number that this type holds SHALL
count as one of it. With an `_UNSIGNED _INTEGER64` operand it SHALL be `_UNSIGNED _INTEGER64`. Any other result SHALL be an
`_INTEGER64`. `NOT` of an unsigned number, and the `NOT` inside `EQV` and `IMP`, SHALL change the bits of that type only.

#### Scenario: NOT of an unsigned number
- **WHEN** `u` is an `_UNSIGNED LONG` of 0, `b` an `_UNSIGNED _BYTE` of 1, and `u = NOT u: b = NOT b: PRINT u; b` runs
- **THEN** it prints ` 4294967295  254 `

#### Scenario: Taking a flag away
- **WHEN** `flags` is an `_UNSIGNED LONG` of 7 and `flags = flags AND NOT 2: PRINT flags` runs
- **THEN** it prints ` 5 `

#### Scenario: NOT of a signed number
- **WHEN** `n` is an `INTEGER` of 5 and `PRINT NOT n; NOT (1 = 2)` runs
- **THEN** it prints `-6 -1 `

### Requirement: The short-circuit operators in the edition next
`_ANDALSO`, `_ORELSE` and `_NEGATE` SHALL take each operand as `IF` takes a condition: true for any number but 0, a fraction
too.

#### Scenario: A fraction
- **WHEN** `d` is .4 and `PRINT d _ANDALSO 1; _NEGATE d` runs
- **THEN** it prints `-1  0 `

### Requirement: Division by zero in the edition next
`/` with a right operand of 0 SHALL raise error 11, as `\` and `MOD` do.

#### Scenario: A share of nothing
- **WHEN** `total` and `n` are 0 and `PRINT total / n` runs in a `TRY` part
- **THEN** nothing is printed, and `ERR` is 11 in the `CATCH` part

### Requirement: No infinite result in the edition next
A computed fraction that is infinite or no number SHALL raise error 6 where it is stored, printed, compared, passed or
turned into text. So SHALL a value too large for the `SINGLE` or `DOUBLE` it is stored in.

#### Scenario: Too large
- **WHEN** `d` is a `DOUBLE` of 1D+308 and `d = d * 10` runs in a `TRY` part
- **THEN** `ERR` is 6 in the `CATCH` part, and `d` is still 1D+308

#### Scenario: Into a SINGLE
- **WHEN** `s` is a `SINGLE`, `d` a `DOUBLE` of 1D+300, and `s = d` runs
- **THEN** it raises error 6

#### Scenario: Large on the way
- **WHEN** `d` is 1D+308 and `PRINT 1 / (d * 10)` runs
- **THEN** it raises no error and prints ` 0 `

### Requirement: Signs before a value in the edition next
A `+` SHALL be allowed before any operand that is a number, and SHALL have no effect. A `+` or a `-` before a string SHALL be a
compile error, also after another operator.

#### Scenario: A plus sign
- **WHEN** `PRINT +5; 5 * +3; 2 ^ +2` runs
- **THEN** it prints ` 5  15  4 `

#### Scenario: Signs before a string
- **WHEN** a line is `PRINT +"a"` or `PRINT "a" + - -"b"`
- **THEN** the compile fails at the sign, and the error says that it needs a number
