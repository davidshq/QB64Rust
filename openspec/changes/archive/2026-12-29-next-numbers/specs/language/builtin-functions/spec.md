## ADDED Requirements

### Requirement: Functions that give a whole number in the edition next
In the edition `next`, `INT`, `FIX`, `_CEIL` and `_ROUND` SHALL give an `_INTEGER64`, and error 6 for a value that it does not hold.
So SHALL `POINT(x, y)`, `_MOUSEX`, `_MOUSEY` and `ERL`, whose values are always whole. `ABS` of a whole number SHALL give an
`_INTEGER64`, and of an `_UNSIGNED _INTEGER64` that type.

#### Scenario: A die
- **WHEN** `n` is a `LONG` and `n = INT(RND * 6) + 1` stands in a program
- **THEN** it compiles, and `n` is from 1 to 6

#### Scenario: Beyond 64 bits
- **WHEN** `d` is 1D+30 and `PRINT INT(d)` runs in a `TRY` part
- **THEN** `ERR` is 6 in the `CATCH` part

#### Scenario: The mouse
- **WHEN** `x` is a `LONG` and a line is `x = _MOUSEX`
- **THEN** it compiles

#### Scenario: The smallest INTEGER
- **WHEN** `i` is an `INTEGER` of -32768 and `PRINT ABS(i)` runs
- **THEN** it prints ` 32768 `

#### Scenario: ABS of a large unsigned number
- **WHEN** `v` is an `_UNSIGNED _INTEGER64` of 18446744073709551615 and `PRINT ABS(v)` runs
- **THEN** it prints ` 18446744073709551615 `

### Requirement: Shifts in the edition next
In the edition `next`, `_SHL` and `_SHR` SHALL give the 64 bits they give in the edition `qb64pe`, as an `_INTEGER64` when the value
shifted has a signed type or is a written number, and as an `_UNSIGNED _INTEGER64` when its type is unsigned.

#### Scenario: A negative number times a shift
- **WHEN** `n` is a `LONG` of -5 and `PRINT n * _SHL(1, 3)` runs
- **THEN** it prints `-40 `

#### Scenario: Taking a bit from a negative number
- **WHEN** `flags` is a `LONG` of -1 and `flags = flags AND NOT _SHL(1, 3): PRINT flags` runs
- **THEN** it prints `-9 `

#### Scenario: An unsigned value
- **WHEN** `v` is an `_UNSIGNED _INTEGER64` of 1 and `PRINT _SHL(v, 63)` runs
- **THEN** it prints ` 9223372036854775808 `

### Requirement: Setting a bit in the edition next
In the edition `next`, `_SETBIT`, `_RESETBIT` and `_TOGGLEBIT` SHALL give the 64 bits they give in the edition `qb64pe`, as an
`_INTEGER64` when the value has a signed type or is a written number, and as an `_UNSIGNED _INTEGER64` when its type is unsigned.

#### Scenario: A bit of a negative number
- **WHEN** `n` is a `LONG` of -16 and `n = _SETBIT(n, 3): PRINT n` runs
- **THEN** it prints `-8 `

#### Scenario: The highest bit of an unsigned value
- **WHEN** `v` is an `_UNSIGNED _INTEGER64` of 0 and `PRINT _SETBIT(v, 63)` runs
- **THEN** it prints ` 9223372036854775808 `

### Requirement: Conversions round once in the edition next
In the edition `next`, `CINT`, `CLNG` and `_ROUND` SHALL round the value itself, half to even, and SHALL raise error 6 for one that the
type does not hold. `CSNG` SHALL give a `SINGLE` and `CDBL` a `DOUBLE`, whatever they are given.

#### Scenario: Just above a half
- **WHEN** `d` is a `DOUBLE` of 2.5000001 and `PRINT CINT(d); CLNG(d); _ROUND(d); CINT(2.5)` runs
- **THEN** it prints ` 3  3  3  2 `

#### Scenario: Out of range
- **WHEN** `PRINT CLNG(3D+9)` runs
- **THEN** it raises error 6

#### Scenario: CSNG of a whole number
- **WHEN** `n` is a `LONG` of 16777217 and `PRINT CSNG(n) = 16777216` runs
- **THEN** it prints `-1 `

### Requirement: Functions that give a fraction in the edition next
In the edition `next`, `SQR`, `SIN`, `EXP`, `LOG` and the other mathematical functions SHALL give a `SINGLE` for a `SINGLE`, a `_FLOAT` for a
`_FLOAT`, and else a `DOUBLE`. `TIMER` and `VAL` SHALL give a `DOUBLE`, and `VAL(s, _FLOAT)` a `_FLOAT`. `_IIF`, `_MIN`, `_MAX` and
`_CLAMP` SHALL give the type that an operator gives for their values.

#### Scenario: A root
- **WHEN** `PRINT SQR(2)` runs
- **THEN** it prints ` 1.414213562373095 `

#### Scenario: Text to a number
- **WHEN** `PRINT VAL("0.1") + 1` runs
- **THEN** it prints ` 1.1 `

#### Scenario: The lesser by value
- **WHEN** `n` is a `LONG` of -1, `u` an `_UNSIGNED LONG` of 5, and `PRINT _MIN(n, u)` runs
- **THEN** it prints `-1 `

#### Scenario: A SINGLE beside a wide whole number
- **WHEN** `s` is a `SINGLE` of 1, `q` a `LONG` of 16777217, and `PRINT _MAX(s, q)` runs
- **THEN** it prints ` 16777217 `

### Requirement: Arguments of built-ins in the edition next
In the edition `next`, an argument of a built-in function or statement SHALL be converted as a store into its slot's type: a
fraction for a whole-number slot SHALL be a compile error, and a value that does not fit SHALL raise error 6. A slot that
takes a color SHALL take any value that a `LONG` or an `_UNSIGNED LONG` holds. No other slot SHALL.

#### Scenario: A column that may be a fraction
- **WHEN** a line is `LOCATE 5, (80 - LEN(t)) / 2`
- **THEN** the compile fails at `(80 - LEN(t)) / 2`, and the error names `\`

#### Scenario: A position on the screen
- **WHEN** a line is `_PRINTSTRING ((640 - w) / 2, 10), t`
- **THEN** it compiles: the position is no whole-number slot

#### Scenario: A color
- **WHEN** a 32-bit screen runs `COLOR _RGB32(255, 0, 0)` and `PSET (1, 1), _RGB32(255, 255, 255)`
- **THEN** no error is raised

#### Scenario: Out of range
- **WHEN** `q` is an `_INTEGER64` of 4294967298 or 3000000000, and `PRINT LEFT$("abcdef", q)` runs
- **THEN** it raises error 6

#### Scenario: An exit code that is out of range
- **WHEN** `q` is an `_INTEGER64` of 4294967299 and `SYSTEM q` or `END q` runs in a `TRY` part
- **THEN** `ERR` is 6 in the `CATCH` part, and the program has not ended

#### Scenario: A written number that is out of range
- **WHEN** a line is `PRINT LEFT$("abcdef", 3000000000)`
- **THEN** the compile fails at `3000000000`

### Requirement: The digits of a negative number in the edition next
In the edition `next`, `HEX$`, `OCT$` and `_BIN$` SHALL write a negative number in the width of its type, and a written one
without a suffix in the narrowest of 16, 32 and 64 bits that holds it.

#### Scenario: A written, a stored and a computed number
- **WHEN** `k` is a `LONG` of -1 and `PRINT HEX$(-1); " "; HEX$(k); " "; HEX$(k + 0)` runs
- **THEN** it prints `FFFF FFFFFFFF FFFFFFFFFFFFFFFF`
