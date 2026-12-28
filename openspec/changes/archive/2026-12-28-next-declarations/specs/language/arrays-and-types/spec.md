## ADDED Requirements

### Requirement: Fixed and resizable arrays in the edition next
In the edition `next`, `DIM name(bounds)` SHALL declare a fixed array: its bounds SHALL NOT change. `DIM name()` SHALL
declare a resizable array without elements, and no scalar. `STATIC` SHALL declare both in the same way, and
`COMMON name()` a resizable one. An array used without `DIM` SHALL be fixed. A second declaration of an array in its
scope SHALL be a compile error. In a procedure a `DIM` SHALL hide a `DIM SHARED` array of the name.

#### Scenario: A resizable array
- **WHEN** a program of `next` holds `DIM b() AS LONG`, `REDIM b(3)`, `b(2) = 5`, `REDIM _PRESERVE b(9)` and
  `PRINT UBOUND(b); b(2)`
- **THEN** it prints ` 9  5 `

#### Scenario: No elements yet
- **WHEN** `PRINT b(0)` runs after `DIM b() AS LONG` in a `TRY` part
- **THEN** `ERR` is 9 in the `CATCH` part

#### Scenario: Bounds from a variable
- **WHEN** `n` is 5 and `DIM a(n) AS LONG` is followed by `REDIM a(9)`
- **THEN** the compile fails at the `REDIM`, and the error says `a` is fixed and how to declare it resizable

#### Scenario: Empty parentheses are no scalar
- **WHEN** `DIM c() AS LONG` is followed by `c = 4`
- **THEN** the compile fails at `c = 4`

#### Scenario: Beside a shared array
- **WHEN** `DIM SHARED b() AS LONG` has bounds 0 to 3, and a SUB of `next` holds `DIM b(9) AS LONG` and stores into it
- **THEN** the shared `b` keeps its bounds and values

#### Scenario: Two dimensions
- **WHEN** a SUB holds `DIM g() AS LONG`, `REDIM g(2, 3)`, `g(2, 3) = 7` and `PRINT UBOUND(g, 2); g(2, 3)`
- **THEN** it prints ` 3  7 `

#### Scenario: The edition qb64pe
- **WHEN** a program of the edition `qb64pe` holds `DIM c() AS LONG: c = 4: PRINT c`
- **THEN** it prints ` 4 `

### Requirement: REDIM in the edition next
In the edition `next`, `REDIM` SHALL only resize an array that is resizable and known where it stands. Of a fixed
array, a name that is no array, and a parameter without `BYREF REDIM` it SHALL be a compile error that shows the
declaration to write. It SHALL need no type; a type written there SHALL be the array's. The array's number of dimensions
SHALL be that of its first `REDIM` or index in the file.

#### Scenario: A misspelled name
- **WHEN** `DIM items() AS LONG` is followed by `REDIM itmes(5)`
- **THEN** the compile fails at `itmes`, and the error says to declare it with `DIM itmes() AS` and a type

#### Scenario: A shared array in a SUB
- **WHEN** `DIM SHARED b() AS LONG` stands above a SUB that holds `REDIM b(4)`, and the main module calls it and prints
  `UBOUND(b)`
- **THEN** it prints ` 4 `

#### Scenario: Another type
- **WHEN** `DIM b() AS LONG` is followed by `REDIM b(5) AS INTEGER`
- **THEN** the compile fails at the `REDIM`

### Requirement: ERASE in the edition next
In the edition `next`, `ERASE` of a fixed array SHALL set each element to its type's first value and keep the bounds,
also where the bounds were found when its `DIM` ran. `ERASE` of a resizable array SHALL take its elements away. Of a
parameter without `REDIM` in its header it SHALL set the elements to their first value, whatever array was passed.

#### Scenario: Bounds from a variable
- **WHEN** `n` is 5 and `DIM a(n) AS LONG: a(1) = 4: ERASE a: PRINT UBOUND(a); a(1)` runs in `next`
- **THEN** it prints ` 5  0 `

#### Scenario: A resizable array lent to a SUB
- **WHEN** a SUB with `BYREF x() AS LONG` runs `ERASE x`, and is called with a resizable array of bounds 0 to 3
- **THEN** the array keeps its bounds, and each element is 0

### Requirement: A DIM that runs again in the edition next
In the edition `next`, a `DIM` without a value that runs again SHALL give each variable its type's first value: 0, an
empty string, list or map, a record of such values, `NOTHING`, an array of new elements with the bounds that hold now,
or a resizable array without elements. In a procedure whose header ends in `STATIC` it SHALL leave the variables as they
are, and SHALL raise error 10 for an array with a bound that is neither a number nor the name of a constant.

#### Scenario: A number, a string and a list in a loop
- **WHEN** a loop of two passes in `next` holds `DIM n AS LONG, s AS STRING, l AS LIST OF LONG`, then `n = n + 1`,
  `s = s + "x"`, `l.Add(1)` and `PRINT n; s; l.Count`
- **THEN** both passes print ` 1 x 1 `

#### Scenario: Arrays in a loop
- **WHEN** a loop over `k` from 1 to 2 in `next` holds `DIM a(3) AS LONG, b(k + 1) AS LONG`, adds 1 to `a(1)` and to
  `b(1)`, and prints `a(1); b(1); UBOUND(b)`
- **THEN** it prints ` 1  1  2 ` and ` 1  1  3 `

#### Scenario: A jump back
- **WHEN** a `GOTO` of `next` jumps back over `DIM n AS LONG`, below which `n = n + 1` stands
- **THEN** `n` is 1 after each run of that line

#### Scenario: A procedure with STATIC in its header
- **WHEN** `SUB Work STATIC` holds `DIM t AS LONG`, `t = t + 1` and `PRINT t`, and is called twice
- **THEN** it prints 1 and 2

#### Scenario: A computed bound in a procedure with STATIC in its header
- **WHEN** `SUB Sized (n AS LONG) STATIC` holds `DIM b(n) AS LONG`, and is called twice
- **THEN** the second call raises error 10 at the `DIM`

### Requirement: Resizing an array whose element is passed BYREF
In the edition `next`, while an element of a resizable array, or a member of one, is a `BYREF` argument of a call that
has not ended, a `REDIM`, an `ERASE` and a `ToArray` of that array SHALL raise error 10 and leave the array as it was.
This SHALL NOT hold for a resize of a member array marked `_DYNAMIC`, which is made.

#### Scenario: A string
- **WHEN** `Change(BYREF a(1))` runs, where `a` is a shared resizable array of strings, and `Change` runs `REDIM a(10)` in
  a `TRY` part and then stores `"seven"` in its parameter
- **THEN** `ERR` is 10 in the `CATCH` part, `a(1)` is `seven`, and the bounds of `a` are as before

#### Scenario: Both the element and the array
- **WHEN** `Both(BYREF a(1), BYREF a())` runs for `SUB Both (BYREF x AS LONG, BYREF REDIM y() AS LONG)`, which runs
  `REDIM y(9)`
- **THEN** error 10 is raised

#### Scenario: Through an array parameter
- **WHEN** a SUB with the parameter `BYREF x() AS STRING` is passed a shared resizable array `a` and runs
  `Change(BYREF x(1))`, and `Change` runs `REDIM a(10)` in a `TRY` part and then stores `"seven"` in its parameter
- **THEN** `ERR` is 10 in the `CATCH` part, `a(1)` is `seven`, and the bounds of `a` are as before

#### Scenario: After the call
- **WHEN** the call has ended, also by an error that a `TRY` further out takes, and `REDIM a(10)` runs
- **THEN** `a` has its new bounds

#### Scenario: Another array
- **WHEN** a SUB that was passed `BYREF a(1)` runs `REDIM b(10)` of another resizable array
- **THEN** `b` has its new bounds

## MODIFIED Requirements

### Requirement: Static arrays
`DIM name(bounds) [AS type]` and `DIM SHARED name(bounds) [AS type]` in the main module, with bounds that are each
one number or the name of one constant (in parentheses or not; a minus before a number is part of the number, also
before `&H5`),
SHALL declare an array of any numeric type, of `_BIT` and `_BIT * n` with or without
`_UNSIGNED`, of `STRING`, of a fixed-length string or of a user type: each
dimension is `upper` (lower bound 0, or the `OPTION BASE` in effect) or `lower TO upper`, each bound rounded half
to even to a whole number; every
element starts at zero, as an empty string, or as NUL bytes for a fixed-length string. The `DIM` line SHALL do
nothing when it runs. An array SHALL be a name
plus a type, in a name space of its own beside scalar variables. An upper bound below its lower bound, and a second
`DIM` with constant bounds of an array that is static, SHALL be compile errors. Such a `DIM` SHALL make a dynamic
array instead (requirement "Dynamic arrays") when `$DYNAMIC` is in effect or a bound is not constant: a bound
with an operator is not, whatever its value (`DIM a(2 + 3)`, `DIM a(k + 1)` and `DIM a(-k)` for a constant `k`
make dynamic arrays, as in the old compiler). An element
of a `_BIT` array SHALL hold what a `_BIT` variable of that width holds; `SWAP` of two such elements, `LEN` of
one and console `INPUT` into one SHALL be compile errors, such an element SHALL be passed to a procedure by
value, and `READ` and `INPUT #` SHALL store into one. `DIM name()` with
nothing between the parentheses SHALL declare the scalar variable `name` and no array, as the old compiler does.
In the edition `next` the requirement "Fixed and resizable arrays in the edition next" SHALL hold where it says otherwise.

#### Scenario: Bounds
- **WHEN** `DIM b(-2 TO 3, 5) AS LONG` is declared and `b(-2, 0)` and `b(3, 5)` are assigned and printed
- **THEN** both values are printed, and every other element is 0

#### Scenario: Float bounds
- **WHEN** `DIM a(2.5)` is declared
- **THEN** `PRINT LBOUND(a); UBOUND(a)` prints `0  2`

#### Scenario: Array and scalar of the same name
- **WHEN** `DIM a(3)`, `a = 5` and `a(1) = 2` run
- **THEN** `PRINT a; a(1)` prints `5  2`

#### Scenario: DIM run twice
- **WHEN** `DIM a(5) AS LONG` stands in a `FOR` body that sets `a(1) = a(1) + 1` and runs twice
- **THEN** `a(1)` is 2 after the loop

#### Scenario: Array skipped by GOTO
- **WHEN** `GOTO after`, then `DIM a(5) AS LONG`, then `after: a(3) = 7: PRINT a(3)` run
- **THEN** it prints ` 7 ` (a static array exists from the start of the program)

#### Scenario: Array in a SUB
- **WHEN** `DIM t(5)` stands inside a SUB that is not `STATIC`
- **THEN** `t` is a dynamic array, new on each call (requirement "Arrays in procedures")

#### Scenario: Array used without DIM
- **WHEN** `z(3) = 4` is compiled and no array `z` is declared
- **THEN** `z` is an implicit array (requirement "Implicit arrays")

#### Scenario: Unsigned elements
- **WHEN** `DIM u(2) AS _UNSIGNED INTEGER: u(1) = -1: PRINT u(1); u(2)` runs
- **THEN** it prints ` 65535  0 `

#### Scenario: Bit array
- **WHEN** `DIM b4(3) AS _BIT * 4: b4(0) = 7: b4(1) = 8: b4(3) = 15: PRINT b4(0); b4(1); b4(2); b4(3)` runs
- **THEN** it prints ` 7 -8  0 -1 `

#### Scenario: SWAP of bit elements
- **WHEN** `SWAP b4(0), b4(1)` is compiled for that array
- **THEN** it is a compile error

#### Scenario: DIM with empty parentheses
- **WHEN** `DIM a() AS LONG: a = 100000.5: PRINT a; LEN(a)` runs
- **THEN** it prints ` 100000  4 ` (`a` is a scalar; `a(1)` after it is an array used without `DIM`)

### Requirement: Dynamic arrays
An array SHALL be dynamic when the first declaration of it in the file is a `REDIM`, a `DIM` with a bound that is
not a constant expression, a `DIM` or `STATIC name(bounds)` while `$DYNAMIC` is in effect, a `DIM` in a procedure
that is not `STATIC`, or, while `$DYNAMIC` is in effect, a use without `DIM`. Its bounds SHALL be evaluated, and
its elements made (zero or empty), when the statement runs. `DIM` of a dynamic array that is allocated SHALL raise
error 10 and leave it unchanged, whether it is the statement that allocated it or another; a `DIM` with a bound
that is not constant of an array that is static SHALL raise error 10 likewise. A dimension with no element (its
upper bound one below its lower bound) SHALL raise error 5 and leave the array allocated with those bounds and no
element; a dimension whose upper bound is lower still SHALL raise error 5 and leave the array not allocated
(`studies\39` row 3, always on), and a request the machine cannot hold SHALL end the program with "Out of memory",
which no error handler receives. With the fix `dim-empty-error` on (spec `compiler/fixes`), a dimension with no
element SHALL raise error 5 and leave the array not allocated, and a statement whose bound raises an error SHALL
allocate nothing. Otherwise a bound whose evaluation raises an error SHALL NOT
stop the allocation. Using an element of a dynamic array that is not allocated, and `LBOUND` or `UBOUND` of it,
SHALL raise error 9. An array used without `DIM` while `$DYNAMIC` is in effect SHALL be allocated by the first
statement in the file that names it, where that statement evaluates the name: when the statement runs again the
allocation SHALL raise error 10 as an error of that statement, after what the statement did before (the earlier
items of a `PRINT`, `WRITE` or `READ`, the prompt of an `INPUT`) and in place of what it does after. One first
named in a bound of `REDIM` SHALL be dynamic wherever it stands and SHALL be allocated as that `REDIM` allocates
(anew on each run, or kept under `_PRESERVE`), raising no error 10. A dimension whose bounds are constants SHALL be checked when compiling as
in a static array, whatever the other dimensions are: a single negative bound, and `lower TO upper` in the wrong
order, SHALL be compile errors. A `DIM` or `REDIM` with another number of dimensions than the array has SHALL be
a compile error. A `DIM` or `REDIM` of several arrays SHALL be one statement: an error in the allocation of one
SHALL NOT keep the arrays after it in the list from being allocated, a second allocation that would raise error
10 SHALL raise nothing while that error is pending, and `RESUME NEXT` SHALL go on after the whole list.
In the edition `next` the requirements "Fixed and resizable arrays in the edition next" and "A DIM that runs
again in the edition next" SHALL hold where they say otherwise.

#### Scenario: A constant dimension beside a variable one
- **WHEN** `DIM half(n TO 2, -1)` or `DIM part(n, 3 TO 1)` is compiled for a variable `n`
- **THEN** each is a compile error; `DIM none(n TO 2)` compiles, and with `n = 3` raises error 5 when it runs

#### Scenario: A second constant DIM below $DYNAMIC
- **WHEN** `DIM st(5) AS LONG` is followed, below a line `'$DYNAMIC`, by `DIM st(5) AS LONG: PRINT UBOUND(st)` under
  a handler that prints `ERR` and resumes next
- **THEN** it compiles, the handler prints 10, and ` 5 ` is printed

#### Scenario: Bound from a variable
- **WHEN** `n = 4: DIM d(n) AS LONG: d(4) = 9: PRINT UBOUND(d); d(4)` runs
- **THEN** it prints ` 4  9 `

#### Scenario: DIM twice at run time
- **WHEN** `n = 4: DIM d(n) AS LONG: d(1) = 5: DIM d(n + 1) AS LONG` runs under a handler that prints `ERR` and
  resumes next, then `PRINT UBOUND(d); d(1)`
- **THEN** the handler prints 10, then ` 4  5 ` is printed

#### Scenario: $DYNAMIC
- **WHEN** a line `'$DYNAMIC` stands above `DIM a(5) AS LONG`, followed by `REDIM a(8) AS LONG: PRINT UBOUND(a)`
- **THEN** it prints ` 8 ` (without the metacommand the `REDIM` raises error 10)

#### Scenario: No element
- **WHEN** `n = -1: DIM d(n) AS LONG` runs under the same handler, then `PRINT LBOUND(d); UBOUND(d)`, then `d(0) =
  1`
- **THEN** the handler prints 5, then ` 0 -1 ` is printed, then the handler prints 9

#### Scenario: Fewer than no element
- **WHEN** `n = -3: DIM d(n) AS LONG` runs under the same handler, then `PRINT UBOUND(d)`
- **THEN** the handler prints 5, then the handler prints 9: the array is not allocated (`studies\39` row 3, always
  on; a `DIVERGENCES-QB64PE.md` row; the old compiler ends with "Out of memory", which the handler does not receive)

#### Scenario: Fix dim-empty-error
- **WHEN** `n = -1: DIM d(n) AS LONG` and `DIM s(ASC("")) AS LONG` run under the same handler with the fix
  `dim-empty-error` on, each followed by `PRINT UBOUND(…)`
- **THEN** for each the handler prints 5, then 9: nothing is allocated after an error in the statement

#### Scenario: A bound with an operator
- **WHEN** `DIM a3(2 + 3) AS LONG: REDIM a3(20) AS LONG: PRINT UBOUND(a3)` runs, and `DIM a1(5) AS LONG: REDIM
  a1(20) AS LONG: PRINT UBOUND(a1)` under the same handler
- **THEN** the first prints ` 20 ` (a dynamic array); for the second the handler prints 10 and ` 5 ` is printed

#### Scenario: Two DIM statements
- **WHEN** `DIM a(5) AS LONG` is followed by `n = 3: DIM a(n) AS LONG: PRINT UBOUND(a)` under the same handler
- **THEN** the handler prints 10, then ` 5 ` is printed

#### Scenario: Several arrays in one DIM, run twice
- **WHEN** `DIM du(i + 1), dv(i + 3)` runs for `i` 1 and 2, with `ERASE dv` before the second run, under the same
  handler, and `PRINT UBOUND(du); UBOUND(dv)` follows
- **THEN** the handler prints 10 once and ` 2  5 ` is printed

#### Scenario: A bound that raises
- **WHEN** `DIM s(ASC("")) AS LONG: PRINT UBOUND(s)` runs under the same handler
- **THEN** the handler prints 5, then ` 0 ` is printed

#### Scenario: Used without DIM below $DYNAMIC
- **WHEN** below a line `'$DYNAMIC`, `im(3) = 4: PRINT UBOUND(im): REDIM im(20): PRINT UBOUND(im)` runs
- **THEN** it prints ` 10 `, then ` 20 `; with the first statement skipped by `GOTO`, `UBOUND(im)` raises error 9

#### Scenario: The first use run three times
- **WHEN** below a line `'$DYNAMIC`, `FOR i = 1 TO 3: im(3) = im(3) + 1: NEXT: PRINT im(3)` runs under a handler
  that prints `ERR` and resumes next
- **THEN** the handler prints 10 twice, then ` 1 ` is printed (the store of the second and third round is skipped)

#### Scenario: The first use in a later item
- **WHEN** below a line `'$DYNAMIC`, `FOR i = 1 TO 2: PRINT " x"; dp(1); " y";: NEXT` runs under such a handler
- **THEN** it prints ` x 0  y x`, then the handler prints 10 (the second round prints its first item, then the
  allocation raises)

#### Scenario: The first use in a bound of REDIM
- **WHEN** `FOR i = 1 TO 2: REDIM rb(rc(1) + i): PRINT UBOUND(rb);: rc(1) = 5: NEXT: REDIM rc(20): PRINT UBOUND(rc)`
  runs, with no `$DYNAMIC`
- **THEN** it prints ` 1  2  20 ` and raises no error (`rc` is dynamic and each round makes it anew)

### Requirement: REDIM
`REDIM [SHARED] name(bounds) [AS type]` SHALL declare the dynamic array if it does not exist and SHALL give it new
bounds and new elements (zero or empty) each time it runs. Without a type, `REDIM` of an array declared with `AS`
SHALL keep that type. `REDIM` of a static array SHALL raise error 10 and leave it unchanged. Another number of
dimensions than the array has, another type written with `AS` than the array was declared with, and a change
between `STRING` and `STRING * n` or of n, SHALL be compile errors. A dimension with no element, a lower upper
bound still and a bound that raises SHALL behave as for `DIM` (requirement "Dynamic arrays"), the old elements
being gone. `REDIM name()` and `REDIM name AS type` SHALL declare a scalar, as `DIM name()` does. The words after
`REDIM` SHALL be one of `_PRESERVE` and `_RETAIN`, then `SHARED`; `REDIM SHARED _PRESERVE`, `REDIM SHARED
_RETAIN`, both words together in either order, either word twice, `REDIM _RETAIN` with nothing after it and `DIM
_RETAIN` SHALL be compile errors. `SHARED` SHALL
share the array only in the statement that declares it: on a later `REDIM` of the array it SHALL change nothing,
as in the old compiler. `PRESERVE` and `RETAIN` without their underscore SHALL be names like any other (`REDIM
preserve(3)` declares an array of that name).
In the edition `next` the requirement "REDIM in the edition next" SHALL hold where it says otherwise.

#### Scenario: SHARED on a later REDIM
- **WHEN** `REDIM ns(3) AS LONG`, then `REDIM SHARED ns(4) AS LONG: PRINT UBOUND(ns)` run
- **THEN** it prints ` 4 `, and `ns` is not visible in a SUB below

#### Scenario: New bounds, new elements
- **WHEN** `REDIM r(5) AS LONG: r(2) = 7: REDIM r(1 TO 20) AS LONG: PRINT LBOUND(r); UBOUND(r); r(2)` runs
- **THEN** it prints ` 1  20  0 `

#### Scenario: Type kept
- **WHEN** `REDIM x(5) AS LONG: REDIM x(10): x(1) = 100000: PRINT x(1)` runs
- **THEN** it prints ` 100000 `

#### Scenario: REDIM of a static array
- **WHEN** `DIM s(5) AS LONG: s(1) = 3: REDIM s(9) AS LONG` runs under a handler that prints `ERR` and resumes next,
  then `PRINT UBOUND(s); s(1)`
- **THEN** the handler prints 10, then ` 5  3 ` is printed

#### Scenario: Another number of dimensions
- **WHEN** `REDIM m(2, 3): REDIM m(4)` is compiled
- **THEN** it is a compile error

#### Scenario: Another type
- **WHEN** `REDIM x(5) AS LONG: REDIM x(5) AS INTEGER` is compiled
- **THEN** it is a compile error; `REDIM x&(7)` in its place names the same array and `REDIM x!(7)` another one

#### Scenario: REDIM of an array made by DIM
- **WHEN** `n = 3: DIM x(n) AS LONG: REDIM x(7): x(1) = 100000: PRINT UBOUND(x); x(1)` runs
- **THEN** it prints ` 7  100000 `

#### Scenario: The words after REDIM
- **WHEN** `REDIM a(3) AS LONG` is followed by `REDIM SHARED _RETAIN a(5) AS LONG`, by `REDIM _PRESERVE _RETAIN
  a(5) AS LONG`, by `REDIM _RETAIN _PRESERVE a(5) AS LONG` or by `REDIM _RETAIN _RETAIN a(5) AS LONG`, each in a
  program of its own, or a program holds `REDIM _RETAIN` alone or `DIM _RETAIN a(3) AS LONG`
- **THEN** each program is a compile error, and `REDIM _RETAIN SHARED a(5) AS LONG` in the main module is not

### Requirement: ERASE
`ERASE name[, name…]` of a static array SHALL set every element to zero, an empty string or NUL bytes and keep its
bounds. Of a dynamic array it SHALL release the elements, after which the array is not allocated and may be
allocated again with `DIM` or `REDIM`; of a dynamic array that is not allocated it SHALL do nothing. Anything that
is no declared array SHALL be a compile error: a scalar, a name never used (no array is made for it), `name()`,
an element, a suffix of another type than the array's. A scalar of the array's name SHALL NOT change.
In the edition `next` the requirement "ERASE in the edition next" SHALL hold where it says otherwise.

#### Scenario: Static array
- **WHEN** `DIM a(5) AS LONG: a(2) = 9: ERASE a: PRINT UBOUND(a); a(2)` runs
- **THEN** it prints ` 5  0 `

#### Scenario: Dynamic array
- **WHEN** `REDIM d(5) AS LONG: ERASE d: PRINT UBOUND(d)` runs under a handler that prints `ERR` and resumes next,
  then `REDIM d(2) AS LONG: PRINT UBOUND(d)`
- **THEN** the handler prints 9, then ` 2 ` is printed

#### Scenario: Array of a user type with a string member
- **WHEN** `ERASE` runs on a static array of a type with a `STRING` member whose members were set
- **THEN** every numeric member is 0 and every string member is empty

### Requirement: Arrays in procedures
In a SUB or FUNCTION, `DIM` and `REDIM` of an array SHALL make a dynamic array that is new on every call and
released at the end of the call; running the same `DIM` twice in one call SHALL raise error 10. `DIM name()` and
`REDIM name()` with nothing between the parentheses, and `REDIM name [AS type]` without parentheses, SHALL declare
a scalar, as in the main module: a local variable of the procedure (one that lives for the program in a
`SUB … STATIC` or `FUNCTION … STATIC`, above its first `STATIC` statement), as `DIM name [AS type]` declares it.
The item may stand in a list with arrays (`REDIM a(n) AS LONG, i AS LONG`). Such a `REDIM` SHALL do nothing when it
runs: run again in one call it keeps the scalar's value. Below a use of the name, `REDIM name AS type` SHALL declare
a new scalar that the plain name names below it, and `REDIM name` without `AS` SHALL be a compile error, as `DIM`
(the old compiler: "Name already in use"; `verification\v48_x09`, `x10`). `REDIM SHARED` in a procedure SHALL be a
compile error with or without parentheses (`v48_x06`).

`STATIC name(bounds)` with constant bounds SHALL make an array that keeps its elements between calls. It SHALL be
a dynamic array that is allocated when the program starts, below `$DYNAMIC` or not: `ERASE` SHALL release it (a
use then raises error 9), a `REDIM` SHALL give it other bounds, and the next error that reaches a handler SHALL
allocate it again, empty, if it was released (the old compiler writes its allocation where the main module
starts, which a handler enters again). The old compiler writes the bounds into the main module's code as they
are. So a bound whose value is known when compiling (`2 + 3`, an expression of constants) SHALL be taken with
that value, and a bound that names a parameter or a local variable of the procedure SHALL be a compile error that
is not "not supported yet" (the old compiler's C++ build fails, `verification\v24_x121`); one that names an array
of the procedure (a parameter array, a local or `STATIC` one) SHALL be "not supported yet" (not measured). `LEN` of a string
literal SHALL be taken with its value (`verification\v55_x73`). A bound that names a shared main-module variable
or calls a FUNCTION SHALL be read when the start code allocates the array, as in the old compiler: when the
program starts (a shared variable has its first value then, 0 for a number; what a FUNCTION there prints SHALL be
lost), also for a procedure that is never called, and again each time an error reaches a handler while the array
is released, with the values of that moment; while the array is allocated the bound SHALL not be read, so a
FUNCTION in it does not run (`verification\v55_x74`, `x75`, `v60_a1`–`a7`). `STATIC name()` SHALL declare a dynamic array that lives
for the program and is not allocated: a `DIM` of it in the same procedure SHALL allocate it (raising error 10 on
a later call), a `REDIM` SHALL give it new elements and a `REDIM _PRESERVE` keep them; its number of dimensions
SHALL come from what names it first, a `DIM`, a `REDIM`, an index or `LBOUND`/`UBOUND`, and another number later
SHALL be a compile error.

In a `SUB … STATIC` or `FUNCTION … STATIC`, every variable and array first named **above the procedure's first
`STATIC` statement** SHALL live for the program: a scalar keeps its value, a `DIM` with constant bounds is a
static array, one with a bound that is not constant a dynamic array that lives for the program (its `DIM` raises
error 10 on a later call), and an array used without `DIM` a static one. Below that statement the procedure
SHALL be one like any other, as the old compiler has it (`DIVERGENCES-QB45.md` Q-010).

`SHARED name() [AS type]` SHALL name the main-module array of that name and type, declared or used without `DIM`,
which SHALL stand above the procedure in the file (a compile error otherwise; none is made). Below an array of
that name and type that the procedure has already, it SHALL change nothing. A main-module array declared with
`DIM SHARED`, `REDIM SHARED` or `COMMON SHARED` SHALL be visible in the procedures below its declaration in the
file; in a procedure above it, and for any other main-module array, the name SHALL be an implicit array of the
procedure. A `DIM` in a procedure of the name and type of a shared main-module array SHALL be an allocation of
that array, which raises error 10 when it runs; in a procedure with `STATIC` after its header, above its first
`STATIC` statement, a `DIM` with constant bounds of a static one SHALL be the compile error it is in the main
module.

`STATIC` of an array declared, used or listed already in the procedure, `DIM SHARED` and `REDIM SHARED` inside a
procedure, `SHARED name(bounds)` with bounds, and `STATIC` in the main module SHALL be compile errors. `STATIC
name(bounds)` beside a shared main-module **static** array of that name and type SHALL declare an array of the
procedure's own, kept between calls, and leave the shared array untouched, as QuickBASIC 4.5 does
(`verification\qb45\q45_static_local`; `studies\39` row 4, always on; a `DIVERGENCES-QB64PE.md` row; the old compiler
ends the program at the start with "Duplicate definition", `verification\v24_x272`). Beside a shared **dynamic**
array it SHALL name that array in the procedure, its allocation when the program starts being a second allocation
of the shared array, after the array's own, as in the old compiler (`v55_d_static_shared`); with the fix
`static-local-dynamic` on, it SHALL declare an array of the procedure's own as beside a static one. Every use of the
name in the procedure SHALL follow that one answer.

In a procedure, `REDIM name(bounds)` (also `_PRESERVE`, `AS type`, an item of a list) of a shared main-module
array whose bound is the first place in the procedure that names an array used without `DIM` SHALL make the name
and type an array of the procedure in the whole procedure, above that `REDIM` too, as the old compiler does: a
dynamic array that is new on every call and released at its end, also in a `SUB … STATIC`, which nothing
allocates until a `REDIM` runs. The shared array SHALL be left as it was and other procedures SHALL name it
(`verification\v55_x84`, `v24_x268` case 5, `v60_b1`–`b10`). When the array used without `DIM` was named above the
`REDIM` in the procedure, the `REDIM` SHALL give the shared array its bounds (`v60_b7`). In a procedure with
`STATIC` after its header, an array used without `DIM` that a bound of `REDIM` names first SHALL be a dynamic
array that nothing allocates, as below `$DYNAMIC` (`v60_b5`).
In the edition `next` the requirements "Fixed and resizable arrays in the edition next", "REDIM in the edition next" and
"A DIM that runs again in the edition next" SHALL hold where they say otherwise.

#### Scenario: New on each call
- **WHEN** a SUB with `DIM t(5) AS LONG: PRINT t(1): t(1) = 7` is called twice
- **THEN** it prints ` 0 ` both times

#### Scenario: REDIM of a scalar in a SUB
- **WHEN** a SUB with a string parameter `s` holds `REDIM v(LEN(s)) AS LONG, i AS LONG`, then `FOR i = 1 TO
  UBOUND(v): v(i) = i * 100000: NEXT: PRINT v(UBOUND(v)); i`, and is called with `"abc"`
- **THEN** it prints ` 300000  4 ` (`i` is a LONG scalar of the SUB)

#### Scenario: REDIM of a scalar run twice
- **WHEN** a SUB runs `REDIM i AS LONG: PRINT i;: i = i + 5` twice in a loop, and is called twice
- **THEN** each call prints ` 0  5 ` (`verification\v48_b_redim_scalar`)

#### Scenario: STATIC array
- **WHEN** a SUB with `STATIC c(3) AS LONG: c(1) = c(1) + 1: PRINT c(1)` is called three times
- **THEN** it prints ` 1 `, ` 2 `, ` 3 `

#### Scenario: STATIC a() then DIM
- **WHEN** a SUB with `STATIC l() AS LONG`, then `DIM l(3) AS LONG`, then `l(1) = l(1) + 1: PRINT l(1)` is called
  twice under a handler that prints `ERR` and resumes next
- **THEN** it prints ` 1 `, then the handler prints 10 and ` 2 ` is printed

#### Scenario: SUB … STATIC
- **WHEN** `SUB k STATIC` with `DIM a(2) AS LONG: a(1) = a(1) + 1: PRINT a(1)` is called twice
- **THEN** it prints ` 1 `, then ` 2 `

#### Scenario: SHARED array
- **WHEN** the main module has `DIM g(3) AS LONG: g(2) = 8` and a SUB with `SHARED g() AS LONG` prints `g(2)` and sets
  it to 9
- **THEN** the SUB prints ` 8 ` and the main module then prints ` 9 `

#### Scenario: Main array not visible
- **WHEN** the main module has `DIM h(3) AS LONG: h(1) = 5` and a SUB without `SHARED` prints `h(1)` under a
  handler that prints `ERR` and resumes next
- **THEN** the handler prints 9 (the SUB's `h` is an implicit array of its own, which nothing allocates), and
  `h(1)` in the main module is still 5

#### Scenario: Shared array declared below the SUB
- **WHEN** a SUB that prints `a(1)` stands above `DIM SHARED a(3) AS LONG` in the file and is called after `a(1) =
  1`, under the same handler
- **THEN** the handler prints 9; the same SUB placed below the `DIM SHARED` prints ` 1 `

#### Scenario: STATIC a() then REDIM
- **WHEN** a SUB with `STATIC r() AS LONG: REDIM r(3) AS LONG: r(1) = r(1) + 1: PRINT r(1)` is called twice, and
  one with `REDIM _PRESERVE` in place of `REDIM`
- **THEN** the first prints ` 1 ` twice, the second ` 1 `, then ` 2 `

#### Scenario: Recursion
- **WHEN** a FUNCTION with `DIM a(n) AS LONG: a(n) = n` calls itself with `n - 1` down to 1 and adds `a(n)` after
  the call returns
- **THEN** each level still holds its own `a(n)` (the result for 3 is 6)

#### Scenario: Rejected declarations
- **WHEN** a procedure holds `STATIC a(3)` twice, `STATIC a()` then `STATIC a(3)`, `a(1) = 5` then `STATIC a(3)`,
  `DIM SHARED a(3)`, `SHARED a(3)`, or `SHARED a()` for a main array declared below the procedure
- **THEN** each is a compile error

#### Scenario: STATIC with a bound that is not constant
- **WHEN** a SUB with a parameter `n` holds `STATIC v(n) AS LONG`, and one with `STATIC v(2 + 3) AS LONG: v(1) =
  v(1) + 1: PRINT v(1); UBOUND(v)` is called twice
- **THEN** the first is a compile error that is not "not supported yet" (`verification\v24_x121`); the second
  prints ` 1  5 `, then ` 2  5 ` (`v24_x280`)

#### Scenario: STATIC with a bound that names an array of the procedure
- **WHEN** a SUB with a parameter array `pa()` holds `STATIC e(UBOUND(pa)) AS LONG`, one holds `STATIC sb(5) AS
  LONG: STATIC g(UBOUND(sb)) AS LONG`, and one `DIM lc(3) AS LONG: STATIC h(lc(1)) AS LONG`
- **THEN** each is "not supported yet"; a SUB with `SHARED sa() AS LONG: STATIC v(UBOUND(sa)) AS LONG` reads the
  shared array's bound when the program starts

#### Scenario: STATIC beside a shared array
- **WHEN** the main module has `ON ERROR GOTO h` and `DIM SHARED a(3) AS LONG`, and a SUB below holds `STATIC a(5)
  AS LONG`
- **THEN** the program runs; the SUB's `a` has the bounds 0 to 5 and keeps its elements between calls, and the
  shared `a` keeps the bounds 0 to 3 and its elements

#### Scenario: STATIC beside a shared dynamic array, fix on
- **WHEN** the main module has `REDIM SHARED d(3) AS LONG` and `d(1) = 7`, a SUB below holds `STATIC d(5) AS
  LONG` and prints `UBOUND(d)`, and the fix `static-local-dynamic` is on
- **THEN** the SUB prints ` 5 `, and the main module's `d(1)` and `UBOUND(d)` stay 7 and 3

#### Scenario: ERASE of a STATIC array
- **WHEN** a SUB with `STATIC c(2) AS LONG: c(1) = c(1) + 1: PRINT c(1);: ERASE c: PRINT c(1);` is called twice
  under a handler that prints `ERR` and resumes next
- **THEN** each call prints ` 1 `, then the handler prints 9 (the array is released, and the error that reached
  the handler allocated it again, empty)

#### Scenario: Above and below the STATIC statement
- **WHEN** `SUB s STATIC` with `n = n + 1: PRINT n;`, then `STATIC x(2) AS LONG`, then `m = m + 1: PRINT m` is
  called three times
- **THEN** it prints ` 1  1 `, ` 2  1 `, ` 3  1 `

#### Scenario: DIM of a shared array in a SUB
- **WHEN** the main module has `DIM SHARED sa(3) AS LONG` and a SUB with `DIM sa(5) AS LONG: PRINT UBOUND(sa)` is
  called under the same handler
- **THEN** the handler prints 10 and the SUB prints ` 3 `

#### Scenario: SHARED below a local array
- **WHEN** the main module has `DIM a(3) AS LONG: a(1) = 7` and a SUB holds `DIM a(5) AS LONG: a(1) = 1: SHARED a()
  AS LONG: PRINT a(1); UBOUND(a)`
- **THEN** the SUB prints ` 1  5 ` and `a(1)` in the main module is still 7

#### Scenario: STATIC with a bound read when the program starts
- **WHEN** a SUB with `STATIC v(n) AS LONG: v(1) = v(1) + 1: PRINT v(1); UBOUND(v)` reads a shared `n` set to 4
  in the main module before the call, and another with `STATIC v(f) AS LONG` for a FUNCTION `f` that prints `"f"`
  and returns 6 is called twice (`verification\v55_x74`, `x75`)
- **THEN** the first ends with "Subscript out of range" (the array is `v(0 TO 0)`), and the second prints ` 1  6 `,
  then ` 2  6 `, and no `f`

#### Scenario: REDIM of a shared array with a new array in its bound
- **WHEN** the main module has `REDIM SHARED sd(1)`, then `REDIM sd(ASC("") + 6)` in a SUB, then a SUB with `REDIM
  sd(lc(1) + 4): PRINT UBOUND(sd)` is called twice, under a handler that prints `ERR` and resumes next, and the
  main module prints `UBOUND(sd)` after each (`verification\v55_x84`)
- **THEN** each call of the second SUB prints the handler's 9, then ` 4 `, and the main module prints ` 6 `

#### Scenario: The procedure's array above the REDIM
- **WHEN** the main module has `REDIM SHARED sd(1): sd(1) = 11`, and a SUB with `PRINT UBOUND(sd); sd(1)`, then
  `REDIM sd(lc(1) + 4)`, then `PRINT UBOUND(sd); sd(1): sd(1) = 22` is called twice under the same handler
  (`verification\v60_b1`)
- **THEN** each call prints the handler's 9 above the `REDIM` and ` 4  0 ` below it, and the main module still
  has `UBOUND(sd)` 1 and `sd(1)` 11

#### Scenario: STATIC with a FUNCTION bound under handlers
- **WHEN** a SUB holds `STATIC v(f) AS LONG` for a FUNCTION `f` that counts its calls, the program enters a
  handler twice, then the SUB runs `ERASE v` and the program enters the handler again (`verification\v60_a2`)
- **THEN** `f` has run once after the first two handled errors and twice after the third

### Requirement: COMMON
`COMMON name [AS type], …` in the main module SHALL declare each variable as `DIM` does, and `COMMON SHARED` as
`DIM SHARED` does, wherever it stands in the main module. `COMMON name()` SHALL declare a dynamic array that is
not allocated, shared after `COMMON SHARED`; what is written between its parentheses SHALL be ignored. A `DIM` of
that name and type below it SHALL allocate the array when it runs (error 10 if it is allocated), a `REDIM` SHALL
give it new bounds, and a use before either SHALL raise error 9. Its number of dimensions SHALL be that of the
first index, `DIM` or `REDIM` that names it; `LBOUND` and `UBOUND` of it SHALL NOT fix that number. A `DIM`
or `DIM SHARED` without `AS` of an array that `COMMON name() AS type` lists SHALL be a compile error ("AS clause required" in
QuickBASIC 4.5 and PDS 7.1; `DIVERGENCES-QB64PE.md` D-063). A block name
(`COMMON /name/ …`) SHALL be a compile error, as in the old compiler. `COMMON` inside a SUB or FUNCTION, and a second declaration of a `COMMON`
scalar, SHALL be compile errors; `COMMON x` below `COMMON x AS LONG` SHALL be accepted, as in QB64pe. In `COMMON`, a
`_BIT` and a value of a `TYPE` with a `STRING` member SHALL be compile errors, as a variable or as an array that
something gives a number of dimensions (`verification\v106_x01` to `x05`). A value or an array of a `TYPE` with a
dynamic member array SHALL be one too, also when it is declared above the `COMMON` (`verification\v35_x39`, `x63`). An
array of fixed-length strings SHALL be accepted (`DIVERGENCES-QB64PE.md` D-133). What `CHAIN` does with the values is in
`language/builtin-statements`, "CHAIN".
In the edition `next` a `DIM` of the array below its `COMMON` SHALL be a compile error
("Fixed and resizable arrays in the edition next").

#### Scenario: COMMON SHARED scalar
- **WHEN** `COMMON SHARED total AS LONG` stands in the main module, `total = 5` runs, and a SUB prints `total`
- **THEN** the SUB prints ` 5 `

#### Scenario: COMMON SHARED array
- **WHEN** `COMMON SHARED cs() AS LONG`, then `DIM cs(3) AS LONG: cs(2) = 6`, and a SUB prints `cs(2)`
- **THEN** the SUB prints ` 6 `

#### Scenario: DIM without AS of a typed COMMON array
- **WHEN** `COMMON SHARED g() AS DOUBLE` is followed by `DIM g(3)`
- **THEN** it is a compile error: the `DIM` needs its `AS` clause, as in QuickBASIC 4.5 and PDS 7.1
  (`verification\qb45\q45_common_array_dim_no_as`). QB64pe accepts it and makes another array (`v66_c04`)

#### Scenario: COMMON alone is not shared
- **WHEN** `COMMON v AS LONG: v = 5` stands in the main module and a SUB without `SHARED` prints `v`
- **THEN** the SUB prints ` 0 `

#### Scenario: COMMON in a SUB
- **WHEN** `COMMON x` stands inside a SUB
- **THEN** it is a compile error

#### Scenario: COMMON array is dynamic
- **WHEN** `COMMON SHARED a() AS LONG: DIM a(3) AS LONG: a(1) = 5: REDIM a(9) AS LONG: PRINT UBOUND(a); a(1)` runs
- **THEN** it prints ` 9  0 `

#### Scenario: COMMON array never given bounds
- **WHEN** `COMMON a() AS LONG: a(1) = 1` runs under a handler that prints `ERR` and resumes next
- **THEN** the handler prints 9

#### Scenario: Bounds read before the DIM
- **WHEN** `COMMON c(): PRINT UBOUND(c);: DIM c(2, 5): c(1, 2) = 8: PRINT UBOUND(c, 2); c(1, 2)` runs under the
  same handler
- **THEN** it compiles, the handler prints 9, and ` 5  8 ` is printed

#### Scenario: Another type is another array
- **WHEN** `COMMON SHARED a()`, then `DIM a(3) AS LONG: a(2) = 6`, and a SUB prints `a(2)` under the same handler
- **THEN** the handler prints 9 (the LONG array is not the shared one)

#### Scenario: Block name
- **WHEN** `COMMON /blk/ b1 AS LONG` is compiled
- **THEN** it is a compile error
