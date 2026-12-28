# language/enums Specification

## Purpose
Enums: an `ENUM` block declares a type of its own with a fixed set of named members. The compiler refuses a
value of another enum or a plain number where the type is expected. It is a language extension (spec
`compiler/extensions`), accepted only in a file that turns `ENUM` on.

## Requirements

### Requirement: The ENUM block
In a file with the feature `ENUM` on, `ENUM name` SHALL open a block that `END ENUM` closes. Each line
between them SHALL hold one member: a name, optionally followed by `=` and a value. Blank lines, comments
and metacommand lines MAY stand between members, and a colon MAY separate them as it separates the parts
of a `TYPE` block. A block MAY stand wherever a `TYPE` block may. With the
feature's underscore spelling (spec `compiler/extensions`), the words SHALL be `_ENUM` and `END _ENUM`.

#### Scenario: A block
- **WHEN** a file with `$EXTENSIONS:ENUM` holds `ENUM Hue`, `Red`, `Green`, `END ENUM` on four lines, then
  `DIM c AS Hue`, `c = Hue.Green` and `IF c = Hue.Green THEN PRINT "green"`
- **THEN** the program prints `green`

#### Scenario: Members separated by colons
- **WHEN** a file with `$EXTENSIONS:ENUM` holds `ENUM Hue: Red: Green: END ENUM` on one line, as
  `TYPE a: x AS LONG: END TYPE` may stand
- **THEN** `Hue` has the members `Red` and `Green`

#### Scenario: No END ENUM
- **WHEN** a file ends inside an `ENUM` block
- **THEN** the compile fails with an error at the `ENUM` line that says `END ENUM` is missing

#### Scenario: A statement inside
- **WHEN** a block holds the line `PRINT 1`
- **THEN** the compile fails at that line with an error that says a member or `END ENUM` is expected

### Requirement: ENUM where it is no word of the language
In a file with the feature off, or on with the underscore spelling, `ENUM` SHALL be an ordinary name, as in
QB64pe; so SHALL `ENUMNAME$` and `ENUMVALID`. With the feature off, a statement `ENUM name` that is no call
of a SUB named `ENUM` SHALL be an error that says `ENUM` is a language extension and names the line
`$EXTENSIONS:ENUM`. With the underscore spelling, that error SHALL name `_ENUM` as the word to write.

#### Scenario: The block without the line
- **WHEN** a file with no `$EXTENSIONS` line holds `ENUM Hue`, `Red`, `END ENUM`
- **THEN** the compile fails at line 1 with an error that names `$EXTENSIONS:ENUM`

#### Scenario: A SUB named ENUM
- **WHEN** a file with no `$EXTENSIONS` line defines `SUB enum (n)` and holds the statement `enum 3`
- **THEN** the statement is a call of that SUB, as before

#### Scenario: A SUB named ENUM in a file with the underscore spelling
- **WHEN** a file holds `$EXTENSIONS:_ENUM`, an `_ENUM Hue` block, `SUB enum (n)` and the statement
  `enum 3`
- **THEN** the file compiles, and the statement is a call of that SUB

#### Scenario: The plain block in a file with the underscore spelling
- **WHEN** a file holds `$EXTENSIONS:_ENUM` and then `ENUM Hue`, `Red`, `END ENUM`
- **THEN** the compile fails at `ENUM Hue` with an error that names `_ENUM`

### Requirement: The words of the feature are reserved where it is on
In a file with `ENUM` on with its plain spelling, the words `ENUM`, `ENUMNAME$` and `ENUMVALID` SHALL NOT
name a variable, a constant, a procedure, a label, a type or a member. Such a use SHALL be an error that
names the line `$EXTENSIONS:_ENUM` as the way to keep the name. With the underscore spelling, the reserved
words SHALL be `_ENUM`, `_ENUMNAME$` and `_ENUMVALID`, and the plain ones SHALL be ordinary names.

#### Scenario: A variable named enum
- **WHEN** a file holds `$EXTENSIONS:ENUM` and then `enum = 3`
- **THEN** the compile fails at line 2 with an error that names `_ENUM`

### Requirement: Member values
Each member SHALL have a whole-number value that fits a `LONG`. A member without `=` SHALL have the value 0
when it is the first member, and else the value of the member before it plus 1. A value after `=` SHALL be
a constant expression of numbers, operators and the bare names of earlier members of its block. A value
with a fraction, out of a `LONG`'s range, or of another form SHALL be a compile error; none is rounded. A
division by zero, and a whole value too large to compute, SHALL each be reported as such, not as a fraction.

#### Scenario: Counting on after a value
- **WHEN** a block holds `Red`, `Green`, `Blue = 10`, `Violet`
- **THEN** `CLNG` of the four members gives 0, 1, 10 and 11

#### Scenario: An earlier member in a value
- **WHEN** a block holds `Low`, `High = Low + 16`, `Higher`
- **THEN** `CLNG(Level.High)` is 16 and `CLNG(Level.Higher)` is 17

#### Scenario: A value that is no number
- **WHEN** a block holds `Red = "r"`
- **THEN** the compile fails at that line

#### Scenario: A value with a fraction
- **WHEN** a block holds `Half = 7 / 2`
- **THEN** the compile fails at that line; `Eight = 2 ^ 3` compiles, since its value is whole

#### Scenario: One past the largest value
- **WHEN** a block holds `None`, `Big = 2147483647` and then `Bigger`
- **THEN** the compile fails at the line of `Bigger`

#### Scenario: A division by zero, and a value too large
- **WHEN** a block holds `ByZero = 1 / 0`, and another `Huge = 1E20`
- **THEN** the first error says "a member's value divides by zero", and the second "a member's value is too
  large", not that the value is no whole number

### Requirement: Every value once, and a member for zero
Two members of one enum SHALL NOT have the same value, and one member SHALL have the value 0, since a new
variable of the type holds 0. An enum SHALL have at least one member. Each of these SHALL be a compile
error: at the second member of a value, and at the `END ENUM` line for a missing zero or no members.

#### Scenario: The same value twice
- **WHEN** a block holds `Idle = 0` and `Halted = 0`
- **THEN** the compile fails at the line of `Halted`, with an error that names `Idle`

#### Scenario: No member for zero
- **WHEN** a block holds only `Month = 1` and `Capital = 2`
- **THEN** the compile fails at the `END ENUM` line with an error that says a member with the value 0 is
  needed

#### Scenario: A new variable
- **WHEN** `ENUM Hue` starts with `Red` and a program holds `DIM c AS Hue` and `IF c = Hue.Red THEN
  PRINT "red"`
- **THEN** the program prints `red`

### Requirement: Members are named with the enum's name
A member SHALL be named by the enum's name, a dot and the member's name: `Hue.Red`. Outside its block a
member's bare name SHALL NOT name the member. Two enums MAY have a member of the same name. A name after
the dot that is no member SHALL be a compile error that lists the enum's members.

#### Scenario: The bare name is free
- **WHEN** `ENUM Hue` has the member `Red` and a later line is `Red = 3: PRINT Red`
- **THEN** `Red` is a variable, and the line prints ` 3`

#### Scenario: Two enums with one member name
- **WHEN** `ENUM Hue` and `ENUM Light` each have a member `Red`
- **THEN** the program compiles, and `Hue.Red` and `Light.Red` are two values of two types

#### Scenario: No such member
- **WHEN** `ENUM Hue` has `Red` and `Green`, and a line is `c = Hue.Blue`
- **THEN** the compile fails at `Hue.Blue` with an error that lists `Red` and `Green`

### Requirement: The form of the names
An enum's name and a member's name SHALL have no type suffix and no dot. Two members of one enum SHALL NOT
have the same name. Each SHALL be a compile error at the name.

#### Scenario: A suffix
- **WHEN** a block holds the member `Red%`
- **THEN** the compile fails at that line

#### Scenario: The same member twice
- **WHEN** a block holds `Red` and, two lines below, `Red`
- **THEN** the compile fails at the second line

### Requirement: An enum belongs to the whole program
An enum and its members SHALL be usable in every file and every procedure of the program, also above the
block. An enum's name SHALL NOT also name anything else of the program, with any suffix, nor be the part
before the first dot of such a name.

#### Scenario: Above its block
- **WHEN** `DIM c AS Hue: c = Hue.Red` stands above the `ENUM Hue` block
- **THEN** the lines compile

#### Scenario: A variable of the enum's name
- **WHEN** a program holds an `ENUM Hue` block and the line `hue = 3`, or `hue$ = "x"`
- **THEN** the compile fails at that line with an error that says `Hue` is an enum

#### Scenario: A variable of the enum's name in a file with the feature off
- **WHEN** `main.bas` holds `$EXTENSIONS:ENUM` and `ENUM Side`, and includes `old.bi`, which has no
  `$EXTENSIONS` line and holds `side = 1`
- **THEN** the compile fails at `side = 1` in `old.bi` with an error that names the `ENUM Side` line, so
  the enum is renamed

#### Scenario: A TYPE of the same name
- **WHEN** a program holds a `TYPE Hue` block and an `ENUM Hue` block
- **THEN** the compile fails at the name of the second block

### Requirement: What a file with the feature off may use
A file with the feature off MAY use an enum by its name: after `AS`, as `Hue.Red`, as `Hue(n)`, and as a
dimension in `DIM`, and `PRINT` shows its members' names there. The new forms SHALL need the feature in
the file that writes them: the block, `FOR EACH`, an array parameter that names its dimensions, a
`FUNCTION`'s result after `AS`, `ENUMNAME$` and `ENUMVALID`.

#### Scenario: Used from a file with the feature off
- **WHEN** `colors.bi` holds `$EXTENSIONS:ENUM` and `ENUM Hue`, and `main.bas`, with no `$EXTENSIONS`
  line, includes it and holds `DIM c AS Hue: c = Hue(1): PRINT c`
- **THEN** the program compiles; `ENUMNAME$(c)` in `main.bas` would be an undeclared array, as in QB64pe

### Requirement: An enum is not named like a reserved word or a built-in
An enum's name SHALL NOT be a reserved word or the name of a built-in statement or function. It SHALL be a
compile error at the name that says so. A member's name MAY be any other word, a reserved one too, since
it is only written after the enum's name and a dot, or alone on its line in the block. The exceptions
SHALL be the feature's own words (`ENUM`, `ENUMNAME`, `ENUMVALID`, and their underscore forms), and `REM`
and `DATA`, which start a comment or a `DATA` line wherever they stand first.

#### Scenario: An enum named like a statement
- **WHEN** a program holds `ENUM Color`, since `COLOR` is a built-in statement
- **THEN** the compile fails at `Color` with an error that says `COLOR` is a built-in

#### Scenario: A member named like a reserved word
- **WHEN** `ENUM Phase` holds the members `Start`, `Next` and `Stop`, and a line is `p = Phase.Next`
- **THEN** the program compiles

#### Scenario: A member named Enum
- **WHEN** `ENUM Kind` holds the member `Enum`
- **THEN** the compile fails at that line, and `Kind.Enum` anywhere is the same error

#### Scenario: A line Rem in the block
- **WHEN** `ENUM Part` holds the lines `First` and `Rem`
- **THEN** the second line is a comment, and `Part` has one member

#### Scenario: A member named Data
- **WHEN** `ENUM Part` holds the line `Data = 3`
- **THEN** the compile fails at that line with an error that says `DATA` cannot name a member

### Requirement: The enum is a type
An enum's name SHALL be usable as the type after `AS` in `DIM`, `REDIM`, `SHARED`, `STATIC`, `COMMON`, a
parameter and a `TYPE` member, and after the parameter list of a `FUNCTION` header as the type of its
result. `_UNSIGNED` before it, and an enum as a parameter's or result's type in `DECLARE LIBRARY`, SHALL be
compile errors. A value SHALL take 4 bytes, and its bytes in a record or a file SHALL be a `LONG`'s.

#### Scenario: A member of a TYPE
- **WHEN** `TYPE Pixel` holds `tint AS Hue` and `x AS INTEGER`
- **THEN** `LEN` of a `Pixel` is 6

#### Scenario: The bytes in a file
- **WHEN** `c` holds `Hue.Blue`, whose value is 10, and is written with `PUT #1, , c`, and the file is
  read back into a `LONG`
- **THEN** the `LONG` is 10

#### Scenario: A library function
- **WHEN** a `DECLARE LIBRARY` block holds `FUNCTION pick& (BYVAL h AS Hue)`
- **THEN** the compile fails at `Hue` with an error that says to pass `CLNG` of the value as a `LONG`

#### Scenario: A FUNCTION that returns an enum
- **WHEN** a program defines `FUNCTION Mix (a AS Hue) RETURNS Hue` that sets `Mix = Hue.Green`, and holds
  `c = Mix(Hue.Red)`
- **THEN** the program compiles, and `c` holds `Hue.Green`

### Requirement: An array declared by an enum
An enum's name MAY stand as a dimension of an array in `DIM`, `REDIM`, `STATIC`, `SHARED` and `COMMON`:
`DIM cash(Side) AS LONG`. That dimension SHALL run from the smallest member's value to the largest. An index
there SHALL be a value of that enum; a number or a value of another enum SHALL be a compile error at the
index, and so SHALL a range or a start of `_ARRAYCOPY` there. Other dimensions MAY be numbers as before.
`LBOUND` and `UBOUND` SHALL give the two values as numbers.

#### Scenario: One element per member
- **WHEN** `ENUM Side` has `None`, `Union` and `Rebel`, and a program holds `DIM cash(Side) AS LONG`,
  `cash(Side.Union) = 500` and `PRINT cash(Side.Union); LBOUND(cash); UBOUND(cash)`
- **THEN** it prints ` 500  0  2`

#### Scenario: A number as the index
- **WHEN** a line is `cash(1) = 500`
- **THEN** the compile fails at `1` with an error that names `Side` and the conversion `Side(1)`

#### Scenario: Another enum as the index
- **WHEN** a line is `cash(Victory.Month) = 500`
- **THEN** the compile fails at `Victory.Month` with an error that names `Victory` and `Side`

#### Scenario: Two dimensions
- **WHEN** a program holds `DIM losses(Side, 1 TO 12) AS LONG` and `losses(Side.Rebel, 3) = 40`
- **THEN** the program compiles

#### Scenario: A loop over the array
- **WHEN** `s` is declared `AS Side` and a program holds `FOR EACH s IN Side: cash(s) = 100: NEXT`
- **THEN** every element of `cash` that a member names holds 100

#### Scenario: _ARRAYCOPY of part of it
- **WHEN** a line is `_ARRAYCOPY cash(Side.Union TO Side.Rebel) TO other()`, and another is
  `_ARRAYCOPY cash(1 TO 2) TO other()`
- **THEN** the first compiles, and the second fails at `1 TO 2` with an error that names `Side`

### Requirement: REDIM keeps an array's enums
An array declared by an enum SHALL keep that enum in that dimension for as long as it exists. A `REDIM` of
it SHALL name the same enum in the same dimension; a range of numbers or another enum there SHALL be a
compile error at the dimension. Its dimensions of numbers MAY change as for any array. `REDIM _PRESERVE`,
`REDIM _RETAIN` and `ERASE` SHALL work as for any array, and an erased array keeps its enums.

#### Scenario: The same enum again
- **WHEN** a program holds `REDIM cash(Side) AS LONG`, then `cash(Side.Union) = 5` and
  `REDIM _PRESERVE cash(Side) AS LONG`
- **THEN** the program compiles, and `cash(Side.Union)` is 5

#### Scenario: Numbers in place of the enum
- **WHEN** a program holds `REDIM cash(Side) AS LONG` and later `REDIM cash(1 TO 12) AS LONG`
- **THEN** the compile fails at `1 TO 12` with an error that names `Side`

#### Scenario: Another enum
- **WHEN** a program holds `REDIM cash(Side) AS LONG` and later `REDIM cash(Victory) AS LONG`
- **THEN** the compile fails at `Victory` with an error that names `Side`

#### Scenario: A dimension of numbers changes
- **WHEN** a program holds `REDIM losses(Side, 1 TO 12) AS LONG` and later
  `REDIM losses(Side, 1 TO 24) AS LONG`
- **THEN** the program compiles

### Requirement: A plain array parameter does not resize an enum's array
An array declared by an enum, passed to a parameter written `a()`, SHALL be a compile error at the argument
when that procedure has a `REDIM` or `ERASE` of the parameter, or passes it on to a parameter that has
one, at any depth. The error SHALL name the line of that `REDIM` or `ERASE`. A parameter that names its
enums MAY be resized, by the rule of "REDIM keeps an array's enums".

#### Scenario: A SUB that resizes
- **WHEN** `SUB Grow (a() AS LONG)` holds `REDIM a(1 TO 12) AS LONG`, `cash` is declared
  `REDIM cash(Side) AS LONG`, and a line is `Grow cash()`
- **THEN** the compile fails at `cash()` with an error that names the line of the `REDIM`

#### Scenario: One step further
- **WHEN** `SUB Outer (a() AS LONG)` only calls `Grow a()`, and a line is `Outer cash()`
- **THEN** the compile fails at `cash()` with the same error

#### Scenario: A SUB that keeps the enum
- **WHEN** `SUB Grow2 (a(Side) AS LONG)` holds `REDIM _PRESERVE a(Side) AS LONG`, and a line is
  `Grow2 cash()`
- **THEN** the program compiles

### Requirement: An array parameter declared by an enum
An array parameter MAY name what indexes each of its dimensions: an enum, or `LONG` for numbers, as in
`a(Side)` and `l(Side, LONG)`. At least one SHALL be an enum. Inside the procedure each dimension SHALL be
indexed as its name says. The array passed SHALL have as many dimensions, the same enum where one is
named, and numbers where `LONG` is; any other array SHALL be a compile error at the argument.

#### Scenario: The check is kept in a SUB
- **WHEN** `cash` is declared `DIM cash(Side) AS LONG` and passed to `SUB Total (a(Side) AS LONG)`, whose
  body holds `PRINT a(Side.Union)`
- **THEN** the program compiles, and `a(1)` in that body would be a compile error

#### Scenario: An array of numbers passed for it
- **WHEN** `scores` is declared `DIM scores(1 TO 3) AS LONG` and a line is `Total scores()`
- **THEN** the compile fails at `scores()` with an error that names `Side`

#### Scenario: Two enums
- **WHEN** a SUB is declared `SUB Report (t(Side, Phase) AS LONG)` and `tally` was declared
  `DIM tally(Side, Phase) AS LONG`
- **THEN** `Report tally()` compiles, and inside it `t(Side.Rebel, Phase.Start)` is an element

#### Scenario: A dimension of numbers beside an enum
- **WHEN** a SUB is declared `SUB Months (l(Side, LONG) AS LONG)`, `losses` was declared
  `DIM losses(Side, 1 TO 12) AS LONG`, and a line is `Months losses()`
- **THEN** the program compiles; inside the SUB `l(Side.Rebel, 3)` is an element, and `l(1, 3)` and
  `l(Side.Rebel, Side.Union)` are compile errors

#### Scenario: The dimensions in another order
- **WHEN** the same `losses` is passed to a parameter declared `m(LONG, Side) AS LONG`
- **THEN** the compile fails at `losses()` with an error that names the first dimension

#### Scenario: Only LONG
- **WHEN** a parameter is declared `n(LONG) AS LONG`
- **THEN** the compile fails at the parameter with an error that says to write `n()`

### Requirement: A plain array parameter takes numbers
An array parameter written with empty parentheses, `a() AS LONG`, SHALL take any array of its element type,
also one declared by an enum, and SHALL be indexed by numbers inside the procedure. It is the stated way to
work on such an array by number.

#### Scenario: The escape
- **WHEN** `cash` is declared `DIM cash(Side) AS LONG` and passed to `SUB Dump (a() AS LONG)`, whose body
  holds `PRINT a(1)`
- **THEN** the program compiles, and the line prints the element of `Side.Union`, whose value is 1

### Requirement: What may be done with an enum value
A value of an enum SHALL be accepted where its own enum is expected: assigned to a variable of that enum,
passed for a parameter of that enum, compared with a value of that enum by `=`, `<>`, `<`, `>`, `<=` or
`>=` (by the members' values), used in a `SELECT CASE` over that enum, given as the value of a `CONST`,
swapped by `SWAP` with a variable of that enum, and as an index of a dimension declared by it. The other
places that take one are named in this spec: `CLNG`, `ENUMNAME$` and `PRINT`.

#### Scenario: The same enum
- **WHEN** `c` and `d` are declared `AS Hue` and a program holds `c = Hue.Red: d = c: IF d <> Hue.Blue
  THEN PRINT "ok"`
- **THEN** the program compiles and prints `ok`

#### Scenario: A constant
- **WHEN** a program holds `CONST Default = Hue.Green` and `c = Default`, with `c` declared `AS Hue`
- **THEN** the program compiles

#### Scenario: A constant of a constant
- **WHEN** a program holds `CONST Default = Hue.Green`, `CONST Other = Default` and `PRINT ENUMNAME$(Other)`
- **THEN** the program compiles, `Other` is a value of `Hue`, and the line prints `Green`

#### Scenario: A constant of an enum with a suffix
- **WHEN** a program holds `CONST Default = Hue.Green`, and a line is `CONST Other = Default%`, `CONST Other% =
  Default`, `CONST Other% = Hue.Red` or `c = Default%`
- **THEN** the compile fails with "a constant of an enum has no type suffix", at the name that has the suffix
  and naming it

### Requirement: A value of another type is refused
A value of another enum or a number where an enum is expected, and an enum value where a number or a string
is expected, SHALL each be a compile error at the value that names both types. This SHALL hold in an
assignment, an argument, a comparison, a `CASE` item, arithmetic, a logical operator, an array index,
string concatenation, `PRINT USING`, `WRITE`, `INPUT`, `READ`, an argument of `CALL ABSOLUTE`, and a constant
expression (a `CONST`'s arithmetic, an array bound, the length of `STRING * n`).

#### Scenario: Another enum
- **WHEN** `c` is declared `AS Hue` and a line is `c = Fruit.Apple`
- **THEN** the compile fails at `Fruit.Apple` with an error that names `Fruit` and `Hue`

#### Scenario: An argument of another enum
- **WHEN** `SUB Draw (mode AS Redraw)` is called with `Draw Victory.Month`
- **THEN** the compile fails at `Victory.Month`

#### Scenario: A plain number
- **WHEN** `c` is declared `AS Hue` and a line is `c = 3`
- **THEN** the compile fails at `3` with an error that names the conversion `Hue(3)`

#### Scenario: A variable that was never declared
- **WHEN** no line declares `c` and a line is `c = Hue.Red`
- **THEN** the compile fails at `Hue.Red` with an error that says `c` is a `SINGLE` and names `DIM c AS Hue`

#### Scenario: Arithmetic
- **WHEN** a line is `n = Hue.Red + 1`
- **THEN** the compile fails at `Hue.Red` with an error that names `CLNG`

#### Scenario: A constant expression
- **WHEN** a program holds `CONST Default = Hue.Green` and a line is `CONST n = Default * 10`,
  `CONST n = Hue.Red * 10` or `DIM s AS STRING * Default`
- **THEN** the compile fails at `Default` or `Hue.Red` with an error that names the enum `Hue` and says it
  is no number in a constant expression; it names no `CLNG`, which a `CONST` cannot use

#### Scenario: WRITE
- **WHEN** `c` is declared `AS Hue` and a line is `WRITE #1, c`
- **THEN** the compile fails at `c` with an error that names `CLNG` and `ENUMNAME$`

### Requirement: PRINT shows a member's name
An enum value as an item of `PRINT`, `LPRINT` or `PRINT #` SHALL print as a string prints, with no blank
before or after it: the member's name as its block spells it. A value that is no member ("Bytes that are no
member") SHALL print the enum's name and the number in parentheses, with `-` before a negative number, and
SHALL raise no error.

#### Scenario: A quick look
- **WHEN** `c` holds `Hue.Green` and a line is `PRINT "tint: "; c; "!"`
- **THEN** it prints `tint: Green!`

#### Scenario: Two values side by side
- **WHEN** `c` holds `Hue.Red`, `d` holds `Hue.Green`, and a line is `PRINT c; d`
- **THEN** it prints `RedGreen`, as two strings print

#### Scenario: A value that is no member
- **WHEN** `r.tint` holds 99 after a `GET`, and no member of `Hue` is 99
- **THEN** `PRINT r.tint; "!"` prints `Hue(99)!`

#### Scenario: A negative value that is no member
- **WHEN** `r.tint` holds -3 and no member of `Hue` is -3
- **THEN** `PRINT #1, r.tint; "!"` writes `Hue(-3)!` to the file

### Requirement: From an enum value to a number
`CLNG(value)` SHALL give the member's value as a `LONG`. No other function SHALL take an enum value as a
number.

#### Scenario: The value
- **WHEN** `Hue.Blue` is 10 and a line is `PRINT CLNG(Hue.Blue) + 1`
- **THEN** it prints ` 11`

### Requirement: From a number to an enum value
The enum's name with one argument of an integer type in parentheses, `Hue(n)`, SHALL give the member whose
value equals `n`. The comparison SHALL be exact, in the argument's own type, with no rounding and no
narrowing: a value outside the range of a `LONG` equals no member. An argument of type `SINGLE`, `DOUBLE`
or `_FLOAT` SHALL be a compile error that names `CLNG`. When no member has the value it SHALL raise
run-time error 5, or be a compile error for a constant.

#### Scenario: A value from a file
- **WHEN** `n` is a `LONG` that holds 10, `Hue.Blue` is 10, and a line is `c = Hue(n)`
- **THEN** `c` holds `Hue.Blue`

#### Scenario: No such value at run time
- **WHEN** `n` holds 99, no member of `Hue` is 99, and a line is `c = Hue(n)` with no error handler
- **THEN** the program stops with error 5 at that line

#### Scenario: A number with a fraction
- **WHEN** `x` is a `SINGLE` and a line is `c = Hue(x)`
- **THEN** the compile fails at `x` with an error that names `CLNG`

#### Scenario: A value too large for a LONG
- **WHEN** `big` is an `_INTEGER64` that holds 4294967306, and `Hue.Blue` is 10
- **THEN** `c = Hue(big)` raises error 5, and does not give `Hue.Blue`

#### Scenario: No such value at compile time
- **WHEN** no member of `Hue` is 99 and a line is `c = Hue(99)`
- **THEN** the compile fails at that line

### Requirement: A conversion's error behaves as a built-in function's
An error 5 from `Hue(n)`, `Hue(name$)` or `ENUMNAME$` SHALL behave as a built-in function's error 5 in the
same place does, for `ERL`, `RESUME` and `RESUME NEXT`. The model SHALL be `ASC("")` for a conversion and
`CHR$(-1)` for `ENUMNAME$`. Where the model's statement goes on with 0 or an empty string, a conversion
SHALL give the member whose value is 0, and `ENUMNAME$` an empty string. The argument SHALL be evaluated
once, before the check.

#### Scenario: RESUME NEXT after a conversion
- **WHEN** `c = Hue(n)` fails under a handler that ends in `RESUME NEXT`
- **THEN** the program goes on where it goes on after `a = ASC("")` under the same handler; `c` is changed
  only if `a` is changed there, and then holds the member whose value is 0

#### Scenario: RESUME NEXT after ENUMNAME$
- **WHEN** `s$ = ENUMNAME$(r.tint)` fails under the same handler, `r.tint` holding no member
- **THEN** the program goes on where it goes on after `s$ = CHR$(-1)`; `s$` is changed only if it is
  changed there, and then is empty

#### Scenario: RESUME after the cause is fixed
- **WHEN** the handler sets `n` to a member's value and ends in `RESUME`
- **THEN** the statement runs again and `c` holds that member

#### Scenario: An argument with a side effect
- **WHEN** `Count&` is a FUNCTION that adds 1 to a shared counter, and `c = Hue(Count&)` fails under
  `RESUME NEXT`
- **THEN** the counter has gone up by exactly 1

#### Scenario: Inside a larger expression
- **WHEN** a line is `IF Hue(n) = Hue.Red OR Check& THEN`, and `Hue(n)` fails under `RESUME NEXT`
- **THEN** `Check&` is called as often as it is in `IF ASC("") = 0 OR Check& THEN` under the same handler

### Requirement: Whether a number is a member's value
`ENUMVALID(name, n)` SHALL give -1 when `name(n)` would give a member, and 0 when it would raise error 5,
by the same rule for the argument's type and range. It SHALL raise no error. A `SINGLE`, `DOUBLE` or
`_FLOAT` argument SHALL be the same compile error as in the conversion.

#### Scenario: A check before the conversion
- **WHEN** no member of `Hue` is 99 and a line is `IF ENUMVALID(Hue, 99) THEN PRINT "yes" ELSE PRINT
  "no"`
- **THEN** it prints `no`

### Requirement: A member's name as a string, and back
`ENUMNAME$(value)` SHALL give the member's name as its block spells it, without the enum's name. The enum's
name with one string in parentheses, `Hue(name$)`, SHALL give the member whose name equals the string
exactly, letter case ignored: blanks are not removed, and `"Hue.Green"` is no member's name. When no member
has that name it SHALL raise run-time error 5, or be a compile error for a string constant.

#### Scenario: The name
- **WHEN** `c` holds `Hue.Green` and a line is `PRINT ENUMNAME$(c)`
- **THEN** it prints `Green`

#### Scenario: From a name
- **WHEN** a line is `c = Hue("green")`
- **THEN** `c` holds `Hue.Green`

#### Scenario: No such name
- **WHEN** `s$` holds `"Pink"`, no member of `Hue` is named `Pink`, and a line is `c = Hue(s$)`
- **THEN** the program stops with error 5 at that line

### Requirement: A loop over all members
`FOR EACH variable IN name` SHALL run its body once for each member of the enum `name`, in the order of the
block, with the variable holding that member; `NEXT` SHALL close it and `EXIT FOR` SHALL leave it. The
variable SHALL be of that enum, and of a kind a `FOR` counter may be. A change of the variable in the body
SHALL NOT change which member comes next.

#### Scenario: Every member
- **WHEN** `ENUM Hue` has `Red`, `Green` and `Blue = 10`, `c` is declared `AS Hue`, and a program holds
  `FOR EACH c IN Hue: PRINT ENUMNAME$(c); CLNG(c): NEXT`
- **THEN** it prints `Red 0`, `Green 1` and `Blue 10` on three lines

#### Scenario: A variable of another type
- **WHEN** `n` is a `LONG` and a line is `FOR EACH n IN Hue`
- **THEN** the compile fails at `n`

### Requirement: How a FOR EACH loop is closed and left
A `FOR EACH` loop SHALL be closed by `NEXT`, by `NEXT` and its variable, or by a list of `NEXT`
variables, by the rules for `FOR`. `_CONTINUE` SHALL go on with the next member, and `EXIT FOR` and `GOTO`
SHALL leave it as they leave a `FOR`. When the loop ends after its last pass, the variable SHALL hold the
last member, also if the body changed it. After `EXIT FOR` or a `GOTO` out, it SHALL keep the value it has
there.
In the edition `next` the variable SHALL instead hold after the last pass what the body left in it, as after a loop
over a list.

#### Scenario: NEXT with the variable
- **WHEN** `c` is declared `AS Hue` and a program holds `FOR EACH c IN Hue: PRINT c: NEXT c`
- **THEN** the program compiles and prints each member

#### Scenario: NEXT with another variable
- **WHEN** a line is `FOR EACH c IN Hue: NEXT d`
- **THEN** the compile fails with the error that `FOR c = 1 TO 2: NEXT d` gives

#### Scenario: A NEXT list
- **WHEN** a program holds `FOR i = 1 TO 2: FOR EACH c IN Hue: PRINT i; c: NEXT c, i`
- **THEN** the program compiles and runs the inner loop once for each `i`

#### Scenario: _CONTINUE
- **WHEN** `ENUM Hue` has `Red`, `Green` and `Blue`, and a program holds
  `FOR EACH c IN Hue: IF c = Hue.Green THEN _CONTINUE` and then `PRINT c: NEXT`
- **THEN** it prints `Red` and `Blue`

#### Scenario: After the last pass
- **WHEN** `FOR EACH c IN Hue: NEXT` runs and is followed by `PRINT c`
- **THEN** it prints `Blue`, the last member

#### Scenario: After EXIT FOR
- **WHEN** a program holds `FOR EACH c IN Hue: IF c = Hue.Green THEN EXIT FOR` and then `NEXT: PRINT c`
- **THEN** it prints `Green`

#### Scenario: Changed by the body, in next
- **WHEN** a program of `next` holds `FOR EACH c IN Hue: c = Hue.Red: NEXT` and then `PRINT c`
- **THEN** it prints `Red`; in the edition `qb64pe` it prints `Blue`

### Requirement: A SELECT CASE over an enum names every member
A `SELECT CASE` or `SELECT EVERYCASE` whose selector is an enum value and that has no `CASE ELSE` SHALL
cover every member: each member SHALL match a `CASE` item that is a member, a range of members or `IS` with
a member. A block that misses a member, or that has a `CASE` item that is no constant, SHALL be a compile
error at the selector that names the missed members or asks for `CASE ELSE`.

#### Scenario: One member missed
- **WHEN** `ENUM Hue` has `Red`, `Green` and `Blue`, `c` is declared `AS Hue`, and `SELECT CASE c` has
  `CASE Hue.Red` and `CASE Hue.Green` and no other `CASE`
- **THEN** the compile fails at `c` on the `SELECT CASE` line with an error that names `Hue.Blue`

#### Scenario: CASE ELSE
- **WHEN** the same block also has `CASE ELSE`
- **THEN** the program compiles

#### Scenario: A range covers the rest
- **WHEN** the same block has `CASE Hue.Red` and `CASE Hue.Green TO Hue.Blue`
- **THEN** the program compiles

#### Scenario: A member added later
- **WHEN** a member `Violet` is added to `ENUM Hue`, and a `SELECT CASE` over a `Hue` named the three
  old members and has no `CASE ELSE`
- **THEN** the compile fails at that `SELECT CASE` with an error that names `Hue.Violet`

### Requirement: Bytes that are no member
A variable of an enum that is filled by its bytes (`GET`, a record read from a file, `_MEMGET`, `POKE`)
SHALL NOT be checked: it MAY then hold a value that is no member. `ENUMVALID(name, CLNG(variable))` SHALL
tell, and `ENUMNAME$` of such a value SHALL raise run-time error 5.

#### Scenario: A record from an old file
- **WHEN** a record with a member `tint AS Hue` is read with `GET` from a file whose bytes there are 99,
  and no member of `Hue` is 99
- **THEN** the `GET` raises no error, `ENUMVALID(Hue, CLNG(r.tint))` is 0, and `ENUMNAME$(r.tint)` raises
  error 5

#### Scenario: A SELECT CASE that names every member
- **WHEN** the same `r.tint` is the selector of a `SELECT CASE` that names every member and has no
  `CASE ELSE`
- **THEN** no `CASE` runs, and no error is raised
