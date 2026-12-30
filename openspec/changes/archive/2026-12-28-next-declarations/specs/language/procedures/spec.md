## ADDED Requirements

### Requirement: A parameter that may resize the caller's array
In the edition `next`, a header MAY write `BYREF REDIM name() [AS type]`. The procedure MAY then `REDIM` the caller's
array, and an `ERASE` there takes its elements away. The call SHALL write `BYREF name()`. Its argument SHALL be a
resizable array, a `BYREF REDIM` parameter, or a member array marked `_DYNAMIC`; any other SHALL be a compile error at
the argument. `BYREF name()` without `REDIM` SHALL take a fixed or a resizable array.

#### Scenario: The caller's array grows
- **WHEN** `SUB Grow (BYREF REDIM x() AS LONG)` runs `REDIM _PRESERVE x(9)`, and a program calls `Grow(BYREF b())` for
  `DIM b() AS LONG` with bounds 0 to 3 and `b(1)` 5, and prints `UBOUND(b); b(1)`
- **THEN** it prints ` 9  5 `

#### Scenario: A fixed array
- **WHEN** `Grow(BYREF a())` is called for `DIM a(3) AS LONG`
- **THEN** the compile fails at the argument, and the error says to declare `a` with `DIM a() AS LONG`

#### Scenario: A parameter without REDIM
- **WHEN** `SUB Fill (BYREF x() AS LONG)` holds `REDIM x(9)`
- **THEN** the compile fails at the `REDIM`, and the error says to write `BYREF REDIM x()` in the header

#### Scenario: Passed on without REDIM
- **WHEN** `SUB Fill (BYREF x() AS LONG)` holds `Grow(BYREF x())`
- **THEN** the compile fails at the argument

#### Scenario: REDIM without BYREF, or on a number
- **WHEN** a header is `SUB S (REDIM x() AS LONG)` or `SUB S (BYREF REDIM x AS LONG)`
- **THEN** the compile fails at `REDIM`

#### Scenario: The edition qb64pe
- **WHEN** a file of the edition `qb64pe` with `PARAMS` on holds the header of `Grow`
- **THEN** the compile fails at `REDIM`, and the error says that the edition `next` has this form

### Requirement: The element type of an array argument in the edition next
In the edition `next`, the elements of an array argument SHALL have exactly the parameter's type, `_UNSIGNED` and
`_OFFSET` included. This SHALL hold for a parameter with `BYREF` and for one that is a copy.

#### Scenario: Signed and unsigned
- **WHEN** an `_UNSIGNED LONG` array is passed to `SUB Show (a() AS LONG)` in `next`
- **THEN** the compile fails at the argument, and the error names both types; in the edition `qb64pe` it compiles

## MODIFIED Requirements

### Requirement: Array parameters
A parameter written `name()` (also with anything between the parentheses, which is ignored: `a(,)`, `a(1)`,
`a(n + 1)`, `a(1 TO 5)`; only a second `(` and the word `AS` there are compile errors) SHALL be
an array parameter, of any element type an array may have, `_BIT` included. Its argument SHALL be a whole array
written `name()`, static or dynamic, allocated or not, whose element type has the parameter's kind and width:
the same number of bits or the same user type, both strings or neither, the same length for a fixed-length
string, both floating-point or neither; `_UNSIGNED` and `_OFFSET` SHALL NOT be compared (an `_UNSIGNED LONG`
array goes to a LONG parameter, which then reads its elements as LONG). Anything else SHALL be a compile error,
also a whole array passed to a parameter that is no array, and an array argument in parentheses (the old compiler
accepts that one and its C++ build fails). A name that names no array, passed in the main module, SHALL become
an implicit array of one dimension, as a use of it with one index would make it; in a SUB or FUNCTION it SHALL be
a compile error. An array parameter and a scalar parameter of one name SHALL be two variables; two array
parameters of one name and type SHALL be a compile error.
The array SHALL be passed by reference: the procedure reads, stores, `DIM`s, `REDIM`s and `ERASE`s the caller's
array with the errors that array's kind gives (error 10 for a static one), and `LBOUND`/`UBOUND` give its bounds.
The number of dimensions of an array parameter SHALL be one number for the whole program: every index count and
`REDIM` in the procedure and every argument passed to it, directly or through another procedure's array
parameter, SHALL agree, wherever the call stands in the file; a disagreement SHALL be a compile error. `LBOUND`
and `UBOUND` of the parameter SHALL NOT count among them. An array listed by `COMMON a()` or `STATIC a()` that is
passed before anything gave it a number of dimensions SHALL have the parameter's from then on.
In the edition `next` the requirements "A parameter that may resize the caller's array" and
"The element type of an array argument in the edition next" SHALL hold where they say otherwise.

#### Scenario: Elements changed in the procedure
- **WHEN** `SUB fill (a() AS LONG)` sets `a(i) = i * 2` from `LBOUND(a)` to `UBOUND(a)` and is called as `fill x()`
  for `DIM x(1 TO 3) AS LONG`
- **THEN** `PRINT x(1); x(2); x(3)` prints ` 2  4  6 `

#### Scenario: REDIM in the procedure
- **WHEN** `SUB grow (a() AS LONG)` does `REDIM _PRESERVE a(10) AS LONG` and is called for `REDIM d(2) AS LONG` with
  `d(2) = 5`
- **THEN** `PRINT UBOUND(d); d(2)` prints ` 10  5 ` in the main module afterwards

#### Scenario: Passed on
- **WHEN** `SUB outer (a() AS LONG)` calls `inner a()` and `SUB inner (b() AS LONG)` sets `b(1) = 4`
- **THEN** the caller's array holds 4 at index 1

#### Scenario: Another element type
- **WHEN** an INTEGER array is passed to `SUB fill (a() AS LONG)`
- **THEN** it is a compile error

#### Scenario: Not an array
- **WHEN** `fill x(1)`, `fill y` or `fill (x())` is compiled for that SUB
- **THEN** it is a compile error

#### Scenario: Signedness is not compared
- **WHEN** an `_UNSIGNED LONG` array is passed to `SUB fill (a() AS LONG)`, which stores -1 in `a(1)`
- **THEN** it compiles and the caller's element prints as ` 4294967295 `

#### Scenario: Static argument and REDIM
- **WHEN** `SUB grow (a() AS LONG)` with `REDIM _PRESERVE a(10) AS LONG` is called for `DIM x(1 TO 3) AS LONG` under
  a handler that prints `ERR` and resumes next
- **THEN** the handler prints 10 and `UBOUND(x)` is still 3

#### Scenario: ERASE in the procedure
- **WHEN** a SUB that does `ERASE a` is called for a static array and for a dynamic one
- **THEN** the static array keeps its bounds with every element 0, and `UBOUND` of the dynamic one raises error 9

#### Scenario: Dimensions from the argument
- **WHEN** `SUB show (m() AS LONG)` prints `UBOUND(m, 2)` and never indexes `m`, and is called once for `DIM y(2, 4)
  AS LONG`
- **THEN** it prints ` 4 `, with the SUB above or below the call

#### Scenario: Dimensions that disagree
- **WHEN** a SUB that stores to `m(1, 2)` is called for an array of one dimension, or a SUB that never indexes its
  parameter is called for an array of one and for an array of two dimensions
- **THEN** each is a compile error

#### Scenario: A name that names no array
- **WHEN** `fill nx(): PRINT nx(1); UBOUND(nx)` is compiled in the main module for `SUB fill (a())` that sets
  `a(1) = 5`, and `fill loc()` stands in a SUB that has no array `loc`
- **THEN** the first prints ` 5  10 `, and the second is a compile error

#### Scenario: A listed array gets the parameter's dimensions
- **WHEN** `COMMON c() AS LONG: make c(): PRINT UBOUND(c, 1); UBOUND(c, 2); c(1, 2)` runs for `SUB make (a() AS
  LONG)` that does `REDIM a(3, 4) AS LONG: a(1, 2) = 7`
- **THEN** it prints ` 3  4  7 `

#### Scenario: Passed down a chain
- **WHEN** upstream's `arrays/array_arg_dimensions_transitive` is compiled (an array handed down three SUBs, the
  innermost printing `UBOUND` of each dimension)
- **THEN** its output equals the old compiler's
