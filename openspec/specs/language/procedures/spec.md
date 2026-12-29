# language/procedures Specification

## Purpose
How SUB and FUNCTION procedures are defined and called, how arguments are passed, and which variables a statement
inside a procedure can see. Every rule is measured with `qb64pe.exe`; the scenarios are tests in
`tests\corpus\slice\` or `tests\frontend\`.

## Requirements

### Requirement: Procedure definitions
A program SHALL be able to define procedures with `SUB name [(params)]` … `END SUB` and
`FUNCTION name[suffix] [(params)]` … `END FUNCTION`, before or after main-module code. `END SUB` SHALL also close a
FUNCTION, and `END FUNCTION` a SUB, with no change to the procedure, as in QB64pe (measured,
`verification\v100_a1`); the edition `next` refuses it (`compiler/editions`). A parameter SHALL be
`name[suffix] [AS type]` with a scalar type, of any numeric type (`_BIT` and `_BIT * n` included) or `STRING`, an
array (`name[suffix]() [AS type]`, requirement "Array parameters") or a user type (requirement "User-type
parameters"); without a suffix or `AS` clause its type SHALL be the default type of its name
(`language/default-types`). A `_BIT` or `_BIT * n` parameter (by `AS` or by suffix) SHALL be accepted as QB64pe
after `fae85f8e1` accepts it. The reference commit fails its own C++ build for one (`DIVERGENCES-QB64PE.md`
D-057). A parameter declared `STRING * n` or `name$n` SHALL be a `STRING`
parameter, its value neither cut nor padded, except that `LEN` of the parameter itself SHALL be the constant n, as
in the old compiler (`verification\v21_c_fixed_args`, `v21_f_fixed_param`); an n that is 0 or negative once read
in 32 bits, and `_UNSIGNED STRING` with or without a length, SHALL be compile errors on a parameter, as in the old
compiler ("Illegal SUB/FUNCTION parameter", `verification\v21_x42`–`x45`). A FUNCTION's type SHALL be given
by its suffix, of any numeric type or `$`, the default type of its name without one; a call of a FUNCTION named
with `` ` `` or `` ~` ``
and no width that writes that suffix SHALL be a compile error, as in the old compiler ("Name already in use",
`verification\v21_x16`, `x17`, `x47`, `v70_h1`), and a call without a suffix SHALL call it as any other FUNCTION
(`v70_h2`); a FUNCTION named with
`$n` SHALL return a string of exactly n bytes, its result cut or padded with spaces as a store into a `STRING * n`,
as the old compiler does (`verification\v21_c_fixed_args`); it SHALL be called and assigned as `f$n`, `f$` or `f`,
and another length (`f$4` for `f$5`) SHALL be a compile error ("Name already in use", `verification\v21_g_fixed_function`,
`v21_x49`). Each call's result SHALL be its own string: two calls in one expression keep both results (the old
compiler returns bytes it has released, so the second call overwrites the first, `DIVERGENCES-QB64PE.md` D-014). Procedures SHALL NOT be nested, and two procedures SHALL
NOT share a name, except that one SUB and one FUNCTION MAY: the old compiler checks a SUB's name only against other
SUBs and a FUNCTION's only against other FUNCTIONs (`qb64pe.bas` 25880–25883). The name as a statement SHALL then
call the SUB and as a value the FUNCTION, in either order of definition, with `DECLARE` lines for both, and inside
the FUNCTION its name SHALL be its result (measured, `verification\v70_a1`–`a5`; InForm's `extensions\HMap64.bi`).

#### Scenario: A SUB and a FUNCTION of one name
- **WHEN** a program defines `FUNCTION f%% (n AS INTEGER)` and then `SUB f (n AS INTEGER)`, which calls `f(n)`, and
  runs `PRINT f(2)`, `f 3` and `CALL f(4)`
- **THEN** the first prints the FUNCTION's result and the other two run the SUB, as in the old compiler
  (`verification\v70_a1`)

#### Scenario: SUB defined before the main code
- **WHEN** a program defines `SUB foo (a AS LONG, b AS LONG)` first and calls `CALL foo(1, 2)` after it
- **THEN** it prints ` foo: 1  2 ` (`PRINT "foo:"; a; b` in the SUB)

#### Scenario: Function called before its definition
- **WHEN** main code prints `twice&(3)` and `FUNCTION twice& (a AS LONG)` assigns `twice& = a * 2` further down
- **THEN** it prints ` 6 `

#### Scenario: Unsigned function and parameter
- **WHEN** `FUNCTION big~& (x AS _UNSIGNED _BYTE)` assigns `big~& = x * 16843009` and main prints `big~&(255)`
- **THEN** it prints ` 4294967295 `

#### Scenario: Bit parameter
- **WHEN** `b AS _BIT * 5` holds 3 and is passed to `SUB s (x AS _BIT * 5)`, which prints `x` and sets `x = 17`
- **THEN** the SUB prints ` 3 ` and `b` is -15 afterwards (17 cut to 5 signed bits; `verification\v21_x20`, D-057)

#### Scenario: Unsigned string parameter
- **WHEN** a program defines `SUB q (t AS _UNSIGNED STRING)`
- **THEN** it is a compile error

#### Scenario: Fixed-length FUNCTION result
- **WHEN** `FUNCTION fs$5 (x AS STRING)` assigns `fs$5 = x` and main prints `"["; fs$5("ab"); "]"; LEN(fs$5("ab"))`
- **THEN** it prints `[ab   ] 5 `

#### Scenario: Two fixed-length FUNCTION results in one expression
- **WHEN** the same `fs$5` prints `"["; fs$5("ab") + fs$5("cd"); "]"`
- **THEN** it prints `[ab   cd   ]` (the old compiler prints `[cd   cd   ]`, D-014)

#### Scenario: Fixed-length string parameter
- **WHEN** `SUB sp (t AS STRING * 5)` prints `"["; t; "]"; LEN(t); LEN(t + "!")` and assigns `t = "much longer
  text"`, and is called as `sp s$` with `s$ = "hello world"` (a SUB named `s` would clash with `s$`: "Name already
  in use")
- **THEN** it prints `[hello world] 5  12 ` and `s$` is `much longer text` afterwards

### Requirement: Calls
A SUB SHALL be called with `CALL name[(args)]` or `name [args]`. A FUNCTION SHALL be called in an expression,
with an argument list or, without parameters, by its name alone; inside the FUNCTION, assigning to its name (with
or without the suffix) SHALL set the result, and any other use of the name SHALL be a call. A call with the wrong
number of arguments, or a string for a number parameter or the reverse, SHALL be a compile error. `EXIT SUB` and
`EXIT FUNCTION` SHALL leave the procedure they are in, whichever kind it is, and SHALL be compile errors in the
main module.

#### Scenario: Function result printed with its own type
- **WHEN** `PRINT twice&(n)` is compiled
- **THEN** the value is formatted as a LONG (not as the `_INTEGER64` an integer operation is believed to be)

#### Scenario: EXIT FUNCTION before the result is set
- **WHEN** a FUNCTION executes `EXIT FUNCTION` before assigning its name
- **THEN** the call returns 0 (numeric) or an empty string

### Requirement: Argument passing
An argument that is a variable written plainly (not in parentheses) with exactly the parameter's type SHALL be
passed by reference: the procedure's assignments to the parameter change the variable. An integer variable, array
element or member of the parameter's width but the other signedness, written plainly, SHALL be passed by reference
too, and so SHALL an `_INTEGER64` or `_UNSIGNED _INTEGER64` one to an `_OFFSET` parameter of either signedness and
the reverse, as the old compiler does (the procedure sees the same bytes read with the parameter's type;
`verification\v21_b_passing`, `v21_g_passing_places`); in parentheses it is a copy. A `_BIT` variable SHALL be
passed by reference only to a `_BIT` parameter of its width, of either signedness, written plainly. To any other
parameter, also one of its storage width, it SHALL be passed as a copy. An element of a `_BIT` array SHALL be a
compile error where a variable would be passed by reference, as in the old compiler ("Cannot pass _BIT array
offsets", `verification\v67_b_elements`). A copy for a `_BIT` parameter SHALL be converted to the parameter's
storage type (a 32-bit integer up to 32 bits, a 64-bit one above), not cut to its width: `s 100` to a `_BIT * 5`
parameter is 100 in the procedure until a store there cuts it (`v67_a_values`, D-057). Any other argument SHALL
be converted as for an assignment to the parameter's type and passed as a temporary copy whose changes are lost.
A string variable passed to a string parameter SHALL be passed by reference.

#### Scenario: By reference
- **WHEN** `n` is a LONG holding 1 and `SUB bump (x AS LONG)` does `x = x + 1`, called as `CALL bump(n)` and as
  `bump n`
- **THEN** `n` is 3 afterwards

#### Scenario: Parentheses and expressions pass a copy
- **WHEN** the same SUB is called as `bump (n)` and as `bump n + 1`
- **THEN** `n` is unchanged

#### Scenario: String variable in parentheses
- **WHEN** `SUB addbang (t AS STRING)` appends `"!"` to `t` and is called as `addbang (s$)`
- **THEN** `s$` has the `"!"` afterwards (a string variable is passed by reference even in parentheses)

#### Scenario: Different type passes a rounded copy
- **WHEN** `2.5` is passed to an INTEGER parameter
- **THEN** the procedure sees 2 (half to even, as for an assignment)

#### Scenario: Same width, other signedness
- **WHEN** `n&` holds -1 and is passed to `SUB show (x AS _UNSIGNED LONG)`, which prints `x` and sets `x = 5`
- **THEN** the SUB prints ` 4294967295 ` and `n&` is 5 afterwards

#### Scenario: Element of the other signedness
- **WHEN** `a(1)` of `DIM a(2) AS _UNSIGNED INTEGER` is set to 65535 and passed to `SUB showsi (x AS INTEGER)`, which
  prints `x` and sets `x = -3`, first as `showsi a(1)`, then (set to 65535 again) as `showsi (a(1))`
- **THEN** the SUB prints ` -1 ` both times, and `a(1)` is 65533 after the first call and 65535 after the second

#### Scenario: _INTEGER64 to an _OFFSET parameter
- **WHEN** `q&&` holds -1 and is passed to `SUB show (x AS _UNSIGNED _OFFSET)`, which prints `x` and sets `x = 7`
- **THEN** the SUB prints ` 18446744073709551615 ` and `q&&` is 7 afterwards

#### Scenario: Bit variable passes a copy
- **WHEN** `b AS _BIT * 5` holds -16 and is passed to `SUB show (x AS LONG)`, which sets `x = 5`
- **THEN** `b` is still -16 afterwards

#### Scenario: Bit variable of the other signedness
- **WHEN** `b AS _BIT * 3` holds 1 and is passed to `SUB t (x AS _UNSIGNED _BIT * 3)`, which sets `x = 6`
- **THEN** `PRINT b` prints ` 6 ` afterwards, a value outside `_BIT * 3` (`verification\v67_c_signs`)

#### Scenario: Bit array element
- **WHEN** `a(1)` of `DIM a(3) AS _BIT * 5` is passed to `SUB s (x AS _BIT * 5)` as `s a(1)`
- **THEN** it is a compile error; `s (a(1))` passes a copy (`verification\v67_b_elements`, `v67_f_element_paren`)

### Requirement: Procedure scopes
Inside a procedure a name SHALL refer to, in this order: a parameter; the FUNCTION's result (when assigned); a
`STATIC` variable of the procedure; a variable named in a `SHARED` statement of the procedure (the main-module
variable of that name and type, created if the main module has none); a main-module variable declared with
`DIM SHARED` **earlier in the file** than the procedure; otherwise a local variable, declared with `DIM` or
implicitly, that is new on every call. A `STATIC` variable SHALL keep its value between calls. Main-module
variables SHALL NOT be visible in a procedure otherwise.

#### Scenario: Implicit local hides nothing
- **WHEN** the main module sets `x = 99` and a SUB sets `x = 5` without `SHARED`
- **THEN** the main module's `x` is still 99 after the call

#### Scenario: STATIC counter
- **WHEN** a SUB with `STATIC n AS LONG` and `n = n + 1: PRINT "count:"; n` is called three times
- **THEN** it prints `count: 1 `, `count: 2 `, `count: 3 `

#### Scenario: SHARED variable
- **WHEN** the main module sets a LONG `g` to 10 and a SUB with `SHARED g AS LONG` prints it and sets it to 20
- **THEN** the SUB prints 10 and the main module then prints 20

#### Scenario: SHARED with a type in an earlier procedure
- **WHEN** a SUB with `SHARED h AS LONG` comes first in the file and the main module then does `h = 9.5`
- **THEN** main's `h` is the LONG `h&` and holds 10

#### Scenario: SHARED without a type
- **WHEN** the main module has `DIM g AS LONG` and `g = 7`, and a SUB with `SHARED g` prints `g`
- **THEN** the SUB prints 0 (its `g` is main's SINGLE `g!`, not the LONG `g`)

#### Scenario: DIM SHARED after the procedure
- **WHEN** a SUB that prints `g` comes before `DIM SHARED g AS LONG` and `g = 7` in the file
- **THEN** the SUB prints 0 (its `g` is a local)

### Requirement: DECLARE lines
`DECLARE SUB` and `DECLARE FUNCTION` lines outside a library SHALL be accepted and ignored, as by the old
compiler: a `DECLARE` that disagrees with the definition, or names a procedure that does not exist, is not an
error; calls are checked against the definition. Nothing after the procedure's name SHALL be checked, as QB64pe
skips such a line whole (measured, `verification\v100_a2`): an `AS type` after a stray comma (`idx, AS LONG`,
`v70_e1`), the FUNCTION's type after the parameters (`v79_a1`), QuickBASIC's `CDECL`, `ALIAS`, `SEG`, `BYVAL` and
`BYREF`, a type no `TYPE` names, the wrong number of parameters, and unbalanced parentheses. On a `SUB` or
`FUNCTION` line, and inside `DECLARE LIBRARY`, these SHALL stay errors (`v79_a2`, `v100_x1`). The edition `next`
refuses every such `DECLARE` line (`compiler/editions`).

#### Scenario: A DECLARE line QB64pe does not read
- **WHEN** a program has `DECLARE SUB Count (SEG e AS NoSuchType, BYVAL n, BYREF q%, extra AS LONG)` and
  `DECLARE SUB Broken (((a b c`, defines `SUB Count (n)` that prints 1 to n, and calls `Count 3`
- **THEN** it compiles and prints ` 1  2  3 `

#### Scenario: SEG on a SUB line
- **WHEN** a program defines `SUB Show (SEG n)`
- **THEN** it is a compile error

#### Scenario: CDECL in a DECLARE
- **WHEN** a program has `DECLARE SUB s CDECL (x AS INTEGER)`, calls `s 3`, and defines `SUB s (x AS INTEGER)` that
  prints its argument
- **THEN** it compiles and prints ` 3 `

#### Scenario: BYVAL in a DECLARE
- **WHEN** a program has `DECLARE SUB s (BYVAL x AS INTEGER, y)`, calls `s 3, 4`, and defines
  `SUB s (x AS INTEGER, y)` that prints its arguments
- **THEN** it compiles and prints ` 3  4 `

#### Scenario: A FUNCTION's type after AS in a DECLARE
- **WHEN** a program has `DECLARE FUNCTION Half (x AS LONG) AS _UNSIGNED _INTEGER64` and defines
  `FUNCTION Half (x AS LONG)` as `Half = x / 2`
- **THEN** it compiles, and `PRINT Half(7)` prints `3.5`

#### Scenario: DECLARE before use
- **WHEN** a program starts with `DECLARE SUB show (v AS LONG)` and defines `SUB show (v AS LONG)` at the end
- **THEN** it compiles and runs as without the `DECLARE` line

#### Scenario: DECLARE that disagrees
- **WHEN** a program has `DECLARE SUB s (a AS LONG)`, calls `s "x"`, and defines `SUB s (a AS STRING)`
- **THEN** it compiles and prints `x`

### Requirement: Reserved names
A variable, parameter or procedure SHALL NOT have a name that, without its suffix, is a keyword or a built-in
written without a required suffix (such as `LEN`, `CLS`, `NAME`, `ERR`), when it has no suffix or `&`; nor the
name of a built-in with its required suffix (such as `LEFT$`). Such a program SHALL be rejected at compile time.
With any other suffix (`$`, `%`, `!`, `#`, `%%`, `&&`, `##`, `~` forms, `` ` ``), a variable, parameter or array of
such a name SHALL be accepted or rejected as the old compiler does, word by word and suffix by suffix, as
`verification\v52_builtin_name_suffixes` records it; where it is accepted it SHALL be an ordinary variable,
parameter or array of that type in every place a name may stand (`DIM`, `DIM SHARED`, `REDIM`, `COMMON SHARED`,
`STATIC`, `SHARED`, a parameter, a name not declared; `v52_x20`–`x37`). A procedure of such a name SHALL be
rejected with a compile error that is not "not supported yet" ("Name already in use" in the old compiler) where
`v52_x28` (`FUNCTION exp$`) and the procedures of `verification\v55_x` record it, and SHALL stay the mark "not
supported yet" for a keyword or suffix they do not record. A `CONST` of such a name SHALL be
rejected with "Name already in use" whatever its suffix, since the old compiler looks a constant's name up without
its suffix (`CONST key$`, `exp$`, `key!`; `v52_x32`, `x67`, `x68`).
A name that matches a built-in only without its required suffix (such as `left`, `chr`) SHALL be
allowed. A main-module variable SHALL NOT have the name of a procedure.

#### Scenario: Parameter named after a statement
- **WHEN** a program declares `FUNCTION greet$ (name AS STRING)`
- **THEN** compiling it fails with an error naming `name`

#### Scenario: Suffix does not free a name
- **WHEN** a program defines `FUNCTION len& (a AS LONG)`
- **THEN** compiling it fails with an error naming `len`

#### Scenario: Name free without the required suffix
- **WHEN** a program defines `SUB chr (a AS LONG)` and has a variable `left`
- **THEN** it compiles

#### Scenario: A keyword with $ as a variable
- **WHEN** a program runs `DIM section$, key$: key$ = "k": PRINT key$` (QB64pe `source\utilities\ini-manager\ini.bm`)
- **THEN** it prints `k`

#### Scenario: A built-in function's name with $ as a parameter
- **WHEN** a program has `SUB s (exp$, base$)` and calls `s "1", "2"`, and the SUB prints `exp$ + base$`
- **THEN** it prints `12`

#### Scenario: The function beside the variable
- **WHEN** a program runs `exp$ = "2": PRINT exp$; EXP(0)`
- **THEN** it prints `2 1`

#### Scenario: A FUNCTION named after a built-in with $
- **WHEN** a program defines `FUNCTION exp$ (a$)`
- **THEN** compiling it fails with an error naming `exp$` that is not "not supported yet" (`verification\v52_x28`)

#### Scenario: A CONST named after a keyword with a suffix
- **WHEN** a program has `CONST key! = 1`
- **THEN** compiling it fails with an error naming `key!`

#### Scenario: Every recorded form
- **WHEN** a form of `v52_builtin_name_suffixes` is compiled
- **THEN** it is a variable where the record says "variable", and a compile error where it says "rejected"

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

### Requirement: User-type parameters
A parameter declared `name AS type` with a user type SHALL take a place of that type (a variable, an array
element, a member, the procedure's own parameter) by reference: the procedure's stores to its members change the
caller's, in a SUB and in a FUNCTION. An element with an index outside its bounds SHALL raise error 9 and the
procedure SHALL NOT be entered. An argument of another type, a number, and a place in parentheses (an internal
error of the old compiler) SHALL be compile errors. A FUNCTION SHALL NOT have a user type as its result. The parameter's `TYPE` SHALL be defined by a block above the procedure's header in the file (at the top level or in a procedure above); one defined only below it SHALL be the old compiler's error "Illegal SUB/FUNCTION parameter". The edition `next`
lifts that rule (spec `compiler/editions`, "Forms only the next edition allows").

#### Scenario: Member changed in the procedure
- **WHEN** `SUB move (p AS pt)` does `p.x = p.x + 1` and is called as `move q` and as `move a(2)`
- **THEN** `q.x` and `a(2).x` are each 1 higher afterwards

#### Scenario: Another type
- **WHEN** a variable of another user type, a number, or `(q)` in parentheses is passed to `SUB move (p AS pt)`
- **THEN** it is a compile error

#### Scenario: Element outside
- **WHEN** `move a(9)` runs for `DIM a(2) AS pt` under a handler that prints `ERR` and resumes next
- **THEN** the handler prints 9 and no element changes

#### Scenario: A parameter's type defined below the procedure
- **WHEN** `SUB use (p AS late)` stands above the program's `TYPE late` block, at the top level or in a SUB below
- **THEN** it is the compile error "Illegal SUB/FUNCTION parameter" at the header, as in the old compiler

#### Scenario: A parameter's type defined in a procedure above
- **WHEN** `TYPE late` is defined in a SUB above `SUB use (p AS late)`
- **THEN** the program compiles and runs as with the old compiler

### Requirement: A statement that names no SUB
A name used as a statement that is no SUB, no keyword and no built-in statement SHALL be a compile error that is
not "not supported yet", with or without arguments, also as the target of `IF c THEN name`, where only a line
number names a line ("Syntax error" in the old compiler). `CALL` of such a name SHALL be such an error too
("Expected CALL sub-name"). A name with one leading underscore that no built-in has, and the name of a SUB written
with a type suffix (`s$ 1`), SHALL be such errors without `CALL` (`verification\v66_c24`, `c19`); after `CALL`,
which no program measured, they SHALL stay "not supported yet".

#### Scenario: A label after THEN
- **WHEN** a program has `IF ASC("") = 7 THEN jumped` and a label `jumped:`
- **THEN** it is a compile error that is not "not supported yet" (`verification\v17_b_if_then_label`)

#### Scenario: A SUB that does not exist
- **WHEN** a program has `UndefinedSub` or `CALL UndefinedSub` alone on a line and defines no such SUB
- **THEN** each is a compile error that is not "not supported yet"
  (`tests\snippets\qb64fresh\error_detection__undefined_sub_call`, `verification\v55_x`)

### Requirement: The name of a fixed-length string FUNCTION elsewhere
A name written `name$n` (a `$` and a length) SHALL be a compile error where the old compiler rejects it: as the
name of a SUB ("Type symbols after a SUB name are invalid"), of a `CONST` ("Invalid constant type") and of a
`TYPE` member ("Invalid name", also `AS STRING * n`), whether a FUNCTION of that name exists or not
(`verification\v56_x19`–`x22`). The old compiler's wording SHALL be the note.

#### Scenario: A SUB of the FUNCTION's name
- **WHEN** a program has `FUNCTION fs$5 (x AS STRING)` and `SUB fs$5` (`verification\v21_x54`)
- **THEN** it is a compile error at the SUB, with the note "Type symbols after a SUB name are invalid"

#### Scenario: A CONST
- **WHEN** a program has `CONST fs$5 = "a"` and the FUNCTION `fs$5` (`verification\v21_x55`)
- **THEN** it is a compile error at the `CONST`, with the note "Invalid constant type"

#### Scenario: A TYPE member
- **WHEN** a `TYPE t` has the member `fs$5 AS STRING` (`verification\v21_x57`)
- **THEN** it is a compile error at the member, with the note "Invalid name"

### Requirement: A program FUNCTION as a statement
A program FUNCTION used as a statement SHALL be a compile error, whatever its name: `f 1` and `f(1)` with the old
compiler's "Syntax error" as the note, and `CALL f(1)` with its "Expected CALL sub-name [(...)]" (measured,
`verification\v21_x56`, `v57_f01`–`f11`).

#### Scenario: A FUNCTION with a fixed-length name
- **WHEN** a program defines `FUNCTION fs$5 (x AS STRING)` and has `CALL fs$5("a")`
- **THEN** the compile fails with an error at the `CALL`, not marked "not supported yet"
  (`verification\v21_x56`)

#### Scenario: Without CALL
- **WHEN** a program defines `FUNCTION g& (a)` and has `g& 1` or `g&(1)`
- **THEN** the compile fails with an error, with "Syntax error" as its note (`verification\v57_f04`, `f05`)

### Requirement: SHARED in the main module
A `SHARED` statement in the main module SHALL be a compile error, with the old compiler's "SHARED must be used
within a SUB/FUNCTION" as its note, whether the name is declared or not. `DIM SHARED` and `REDIM SHARED` SHALL stay
as they are.

#### Scenario: SHARED of a declared variable
- **WHEN** a program has `DIM x AS LONG` and then `SHARED x` in the main module
- **THEN** the compile fails with an error at `SHARED`, not marked "not supported yet"
  (`tests\snippets\qb64fresh\shared_variables__shared_outside_procedure_error`)

#### Scenario: SHARED of a name never declared
- **WHEN** the main module has `SHARED q`
- **THEN** the compile fails with the same error (`verification\v57_e13`)

### Requirement: ALIAS in a DECLARE line
`ALIAS name` in a `DECLARE SUB` or `DECLARE FUNCTION` line outside `DECLARE LIBRARY`, the name quoted or not and
also empty, SHALL be accepted and change nothing, as the old compiler ignores the line (requirement "DECLARE
lines"); the alias names no procedure (measured, `verification\v37_x08`, `v57_a01`–`a04`).

#### Scenario: ALIAS of a program SUB
- **WHEN** a program has `DECLARE SUB s ALIAS t ()` and defines `SUB s`
- **THEN** it compiles and runs as without the `DECLARE` line (`verification\v37_x08`)

#### Scenario: The alias as a statement
- **WHEN** that program also has the statement `t`
- **THEN** the compile fails with an error at `t`, as with no `DECLARE` line (`verification\v57_a04`)

### Requirement: A SUB call with parentheses
In a file where the language extension `CALLPARENS` is on, a SUB SHALL be called as `name(args)`: its name, then
its arguments in parentheses, separated by commas. A SUB with no parameters SHALL be called as `name()` or as
`name` alone. `CALL name(args)` SHALL compile there too and mean the same. This SHALL hold for a SUB of the
program, a SUB of an imported module written with the module's name and a dot, and a SUB of a
`DECLARE LIBRARY` block.

#### Scenario: Two arguments
- **WHEN** a file with `CALLPARENS` on holds `SUB Show (a AS LONG, b AS LONG)`, which prints `a + b`, and the
  line `Show(3, 4)`
- **THEN** it compiles and prints ` 7`

#### Scenario: A module's SUB
- **WHEN** a file with `CALLPARENS` on imports the module `Words`, which exports `SUB Show`, and holds
  `Words.Show(3, 4)`
- **THEN** it compiles and calls the module's SUB with 3 and 4

#### Scenario: No arguments
- **WHEN** a file with `CALLPARENS` on holds `SUB Refresh`, then `Refresh()` and, on the next line, `Refresh`
- **THEN** both lines compile, and each calls the SUB once

#### Scenario: With CALL
- **WHEN** a file with `CALLPARENS` on holds `CALL Show(3, 4)`
- **THEN** it compiles and does what `Show(3, 4)` does

#### Scenario: A blank before the parenthesis
- **WHEN** a file with `CALLPARENS` on holds `Show (3, 4)`
- **THEN** it compiles and does what `Show(3, 4)` does

### Requirement: The parentheses of a call are not part of its argument
In a file where `CALLPARENS` is on, each argument of `name(args)` SHALL be passed as the same argument of
`CALL name(args)` is: a variable written plainly with the parameter's type is passed by reference, and any other
expression as a copy. An argument written in parentheses of its own SHALL be a copy, as it is after `CALL`.

#### Scenario: A variable is passed by reference
- **WHEN** a file with `CALLPARENS` on holds `SUB Bump (x AS LONG)`, which does `x = x + 1`, sets `n` to 1 and
  calls `Bump(n)`
- **THEN** `n` is 2 afterwards

#### Scenario: A copy is asked for
- **WHEN** the same file sets `n` to 1 and calls `Bump((n))`
- **THEN** `n` is 1 afterwards

#### Scenario: The same line with the extension off
- **WHEN** a file with `CALLPARENS` off sets `n` to 1 and calls `Bump(n)`
- **THEN** `n` is 1 afterwards, as in QB64pe

### Requirement: A call without parentheses where they are required
In a file where `CALLPARENS` is on, a call of a SUB whose arguments are not all inside one pair of parentheses
SHALL be a compile error at that call. The error SHALL say that a call takes its arguments in parentheses, and
SHALL show the call as it is to be written when the arguments could be read.

#### Scenario: The old form
- **WHEN** a file with `CALLPARENS` on holds `Show 3, 4`
- **THEN** the compile fails at that line with an error that shows `Show(3, 4)`

#### Scenario: Parentheses around the first argument only
- **WHEN** a file with `CALLPARENS` on holds `Show (3), 4`
- **THEN** the compile fails at that line with an error that shows `Show((3), 4)`

#### Scenario: An expression that starts with a parenthesis
- **WHEN** a file with `CALLPARENS` on holds `Bump (n) + 1`
- **THEN** the compile fails at that line with an error that shows `Bump((n) + 1)`

### Requirement: Built-in statements keep their forms
`CALLPARENS` SHALL change no built-in statement. A statement of the language SHALL be written, and SHALL mean,
the same in a file where the extension is on as in one where it is off.

#### Scenario: Statements with their own forms
- **WHEN** a file with `CALLPARENS` on holds `LOCATE 1, 2`, `PRINT (3) + 4`, `KILL f$` and `_DELAY (1)`
- **THEN** each compiles to what it compiles to with the extension off

### Requirement: CALLPARENS where it is off
In a file where `CALLPARENS` is off, a SUB call SHALL be read as before this change: `name [args]` and
`CALL name[(args)]`, with a parenthesis after the name starting the first argument.

#### Scenario: A program with no switch
- **WHEN** a program of the corpus or the verification suite that has no `$EXTENSIONS` line is built with no
  `[extensions]` table and no edition
- **THEN** the C++ written is the same as before this change

#### Scenario: Two arguments in parentheses, extension off
- **WHEN** a file with `CALLPARENS` off holds `Show(3, 4)`
- **THEN** the compile fails at that line, and the error names `CALLPARENS` and `CALL Show(…)`

### Requirement: RETURN with a value in a FUNCTION
In a file where the language extension `RETURNVALUE` is on, `RETURN expression` in a FUNCTION SHALL give the
expression's value as the FUNCTION's result and leave the FUNCTION. The value SHALL be converted as an
assignment to a variable of the result's type converts it. A `RETURN` with nothing after it in a FUNCTION
SHALL be a compile error. `EXIT FUNCTION` and an assignment to the FUNCTION's name SHALL work as before.

#### Scenario: Leaving a loop with the result
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds a FUNCTION `Find%` that runs `FOR i = 1 TO 5`, holds
  `IF i = 3 THEN RETURN i` in the loop and `RETURN 0` after it, and the line `PRINT Find%`
- **THEN** it prints ` 3`

#### Scenario: A name or a number is a value
- **WHEN** such a file holds a FUNCTION with a local variable `row` holding 7 and the line `RETURN row`, and
  another with the line `RETURN 10`
- **THEN** the first gives 7 and the second gives 10

#### Scenario: In a one-line IF
- **WHEN** such a file holds a FUNCTION with the line `IF x > 0 THEN RETURN 1 ELSE RETURN 2`
- **THEN** it gives 1 for a positive `x` and 2 otherwise

#### Scenario: The name and EXIT FUNCTION
- **WHEN** such a file holds `FUNCTION Two%` with the lines `Two% = 2` and `EXIT FUNCTION`, and `PRINT Two%`
- **THEN** it prints ` 2`, as before this change

#### Scenario: A bare RETURN in a FUNCTION
- **WHEN** such a file holds a FUNCTION with the line `RETURN`
- **THEN** the compile fails at that line

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds a FUNCTION with the line `RETURN 5`
- **THEN** the compile fails at that line with the same error as before this change

### Requirement: A FUNCTION header with RETURNS
Where `RETURNVALUE` or `COLLECTIONS` is on, a FUNCTION header MAY end in `RETURNS type` for one result, with
any type a variable may have. Where `RETURNVALUE` is on, it MAY end in
`RETURNS (name AS type, name AS type, …)` for two or more results. The FUNCTION's name SHALL then have no
suffix. `RETURNS` SHALL stay free as a name elsewhere.

#### Scenario: One result
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds `FUNCTION Greeting (n AS STRING) RETURNS STRING` with
  the line `RETURN "Hello, " + n`, and `PRINT Greeting("Ann")`
- **THEN** it prints `Hello, Ann`

#### Scenario: Two results
- **WHEN** such a file holds
  `FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)` with the line
  `RETURN a \ b, a MOD b`, and the lines `q& = 0: r& = 0`, `q&, r& = DivMod(17, 5)` and `PRINT q&; r&`
- **THEN** it prints ` 3  2 `

#### Scenario: A result without a name
- **WHEN** such a file holds `FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (LONG, LONG)`
- **THEN** the compile fails at the header, and the message says each result needs a name

#### Scenario: One result where only COLLECTIONS is on
- **WHEN** a file with `$EXTENSIONS:COLLECTIONS` holds `FUNCTION Twice (n AS LONG) RETURNS LONG` whose body
  is `Twice = n * 2`, and `PRINT Twice(4)`
- **THEN** it prints ` 8`

#### Scenario: A variable named returns
- **WHEN** such a file holds `returns = 1: PRINT returns`
- **THEN** it compiles and prints ` 1`

### Requirement: The results of a FUNCTION are its variables
In a FUNCTION with several results, each result's name SHALL be a variable of the FUNCTION, of the result's
type, that starts at 0, the empty string or the empty value. A FUNCTION that is left by `EXIT FUNCTION`, or
reaches its end, SHALL give what those variables hold. A result's name that is also a parameter's name, and
an assignment to such a FUNCTION's own name, SHALL each be a compile error.

#### Scenario: Results assigned by name
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds
  `FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)` with the lines
  `quotient = a \ b` and `remainder = a MOD b`, and takes its results into `q&` and `r&` for `DivMod(17, 5)`
- **THEN** `q&` holds 3 and `r&` holds 2

#### Scenario: EXIT FUNCTION after one result is set
- **WHEN** such a file holds a `DivMod` whose body is `quotient = 9` and `EXIT FUNCTION`, and takes its
  results into `q&` and `r&`, which held 5 and 6
- **THEN** `q&` holds 9 and `r&` holds 0

#### Scenario: An assignment to the FUNCTION's name
- **WHEN** such a file holds the `DivMod` above with the line `DivMod = 1`
- **THEN** the compile fails at that line

### Requirement: RETURN with several values
In a FUNCTION with several results, `RETURN` SHALL give as many values as the header has results, separated
by commas, each converted to its result's type, and leave the FUNCTION. All values SHALL be evaluated before
any result is set. Another count of values SHALL be a compile error that names both counts.

#### Scenario: Results of different types
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds
  `FUNCTION Parse (s AS STRING) RETURNS (ok AS LONG, word AS STRING)` that returns `-1, UCASE$(s)`, and takes
  the results into `ok&` and `w$` for `Parse("hi")`
- **THEN** `ok&` holds -1 and `w$` holds `HI`

#### Scenario: Too few values
- **WHEN** such a file holds the `DivMod` above with the line `RETURN a \ b`
- **THEN** the compile fails at that line, and the message says `DivMod` returns 2 values, not 1

#### Scenario: Values that use the results
- **WHEN** such a file holds a `DivMod` whose body is `quotient = 1`, `remainder = 2` and
  `RETURN remainder, quotient`
- **THEN** it gives 2 and 1

### Requirement: Taking several results
Where `RETURNVALUE` is on, a statement `target, target, … = call` SHALL call a FUNCTION with several results
and store each result into the target at its place. A target SHALL be a variable, an array element, an item of a
list or a map, or a member of a record. Where `CALLPARENS` is off, the first target SHALL be a variable or a member
of a record in one, since `Show (1), x = 5` is then a call of the old form; where it is on too, as in the edition
`next`, the first target MAY be any of them (Q22 of the language specification; user, 2026-12-18). The call SHALL be
made first; then each target SHALL be stored, left to right, with the conversion of an assignment. In the edition
`next` the indexes and keys of all targets SHALL be evaluated before the call, from left to right; whether an element
exists is still checked when it is stored.

#### Scenario: A value that goes round
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds
  `FUNCTION Swap (a AS LONG, b AS LONG) RETURNS (first AS LONG, second AS LONG)` with `RETURN b, a`, and the
  lines `m& = 1: n& = 2`, `m&, n& = Swap(m&, n&)` and `PRINT m&; n&`
- **THEN** it prints ` 2  1 `

#### Scenario: A member and an element as targets
- **WHEN** such a file holds `p.x, v&(1) = DivMod(17, 5)`, where `p.x` is a `LONG`
- **THEN** `p.x` holds 3 and `v&(1)` holds 2

#### Scenario: An element as the first target
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE, CALLPARENS` holds `a(1), r = DivMod(17, 5)`
- **THEN** `a(1)` holds 3 and `r` holds 2 (`verification\v96_f1_first_target`)

#### Scenario: The targets' indexes in next
- **WHEN** `a(F(1)), x = Two(F(2))` runs in `next`, where `F` prints its argument and returns it
- **THEN** it prints ` 1  2 `

#### Scenario: A target that is another target's index
- **WHEN** `i` is 1 and `i, a(i) = DivMod(17, 5)` runs in `next`
- **THEN** `i` is 3 and `a(1)` is 2

### Requirement: Where a call with several results may stand
A FUNCTION with several results SHALL be called only as the right side of a statement that takes its
results. A count of targets other than the count of results SHALL be a compile error that names both counts.
Such a call inside an expression, or as a statement of its own, SHALL be a compile error at the call.

#### Scenario: Too many targets
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` and the `DivMod` above holds `a&, b&, c& = DivMod(17, 5)`
- **THEN** the compile fails at that line, and the message says `DivMod` returns 2 values, not 3

#### Scenario: Inside an expression
- **WHEN** such a file holds `PRINT DivMod(17, 5)` or `t& = DivMod(17, 5) + 1`
- **THEN** the compile fails at the call

### Requirement: RETURN leaves a SUB
Where `RETURNVALUE` is on, a `RETURN` with nothing after it in a SUB SHALL leave the SUB. `RETURN` with a
value in a SUB SHALL be a compile error that says a SUB returns none. `EXIT SUB` SHALL work as before.

#### Scenario: Leaving a SUB
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds a SUB with `PRINT "a"`, `RETURN` and `PRINT "b"`, and
  calls it
- **THEN** it prints `a` only, and no error is raised

#### Scenario: EXIT SUB
- **WHEN** such a file holds a SUB with `PRINT "a"`, `EXIT SUB` and `PRINT "b"`, and calls it
- **THEN** it prints `a` only

#### Scenario: A value in a SUB
- **WHEN** such a file holds a SUB with the line `RETURN 5`
- **THEN** the compile fails at that line

### Requirement: GOSUB is off where RETURNVALUE is on
Where `RETURNVALUE` is on, each of these SHALL be a compile error whose message says to write a SUB and call
it: `GOSUB`; `ON … GOSUB`; `RETURN` in the main module, bare or with a label or a line number; and the
`GOSUB label` form of `ON TIMER`, `ON KEY` and `ON STRIG`. Those three statements SHALL take a SUB's name
as before. `GOTO` and `ON … GOTO` SHALL work as before.

#### Scenario: A GOSUB in the main module
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds `GOSUB work`, `END`, the label `work:`, `PRINT "w"`
  and `RETURN`
- **THEN** the compile fails at the `GOSUB` line

#### Scenario: A GOSUB in a SUB
- **WHEN** such a file holds a SUB with the line `GOSUB lab`
- **THEN** the compile fails at that line

#### Scenario: A timer with a label
- **WHEN** such a file holds `ON TIMER(2) GOSUB tick`
- **THEN** the compile fails at that line

#### Scenario: A timer with a SUB
- **WHEN** such a file holds `SUB Tick` and `ON TIMER(2) Tick`
- **THEN** it compiles, and the timer runs `Tick` as before this change

#### Scenario: GOTO
- **WHEN** such a file holds `GOTO done`, `PRINT "skipped"` and the label `done:`
- **THEN** it compiles and prints nothing

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds a SUB with `GOSUB lab`, `PRINT "done"`, `EXIT SUB`, the
  label `lab:`, `PRINT "lab"` and `RETURN`
- **THEN** it prints `lab` and then `done`, as before this change

### Requirement: Arguments are copies where PARAMS is on
A SUB or FUNCTION defined in a file where the language extension `PARAMS` is on SHALL get a copy of each
argument whose parameter is written without `BYREF`. The argument SHALL be converted as for an assignment to
the parameter's type. A store into the parameter SHALL change no variable of the caller. This SHALL hold for
a parameter of every type: a number, a `STRING`, an array, a user type, a list and a map.

#### Scenario: A number
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `SUB Bump (x AS LONG)` with `x = x + 1: PRINT x`, and the
  lines `n& = 1`, `Bump n&` and `PRINT n&`
- **THEN** it prints ` 2` and then ` 1`

#### Scenario: A string
- **WHEN** such a file holds `SUB Shout (s AS STRING)` with `s = UCASE$(s): PRINT s`, and the lines
  `t$ = "hi"`, `Shout t$` and `PRINT t$`
- **THEN** it prints `HI` and then `hi`

#### Scenario: An array
- **WHEN** such a file holds `SUB Clear (a() AS LONG)` with `a(1) = 0: PRINT a(1)`, an array `v&()` with 7
  in `v&(1)`, and the lines `Clear v&()` and `PRINT v&(1)`
- **THEN** it prints ` 0` and then ` 7`

#### Scenario: A record
- **WHEN** such a file holds a `TYPE Point` with a member `x AS LONG`, `SUB Move (p AS Point)` with
  `p.x = p.x + 1`, a variable `q` with 3 in `q.x`, and the lines `Move q` and `PRINT q.x`
- **THEN** it prints ` 3`

#### Scenario: A list
- **WHEN** such a file, with `COLLECTIONS` on too, holds `SUB Fill (l AS LIST OF LONG)` with `l.Add 7`, and
  the lines `Fill nums` and `PRINT nums.Count`
- **THEN** it prints ` 0`

#### Scenario: A FUNCTION
- **WHEN** such a file holds `FUNCTION Depth% (n AS INTEGER)` that gives 0 for `n = 0` and otherwise
  subtracts 1 from `n` and gives `1 + Depth%(n)`, and the lines `k% = 3`, `PRINT Depth%(k%)` and `PRINT k%`
- **THEN** it prints ` 3` and then ` 3`

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds the `Bump` above and the lines `n& = 1`, `Bump n&` and
  `PRINT n&`
- **THEN** it prints ` 2` and then ` 2`, as before this change

### Requirement: What copied arguments stand in place of
For a procedure defined where `PARAMS` is on, "Arguments are copies where PARAMS is on" SHALL stand in place
of "Argument passing", of the sharing in "Array parameters" and "User-type parameters", and of
`language/collections`, "A collection as an argument". A procedure of a `DECLARE LIBRARY` block and a
built-in statement or function SHALL take their arguments as before.

#### Scenario: A built-in statement
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `a = 1: b = 2`, `SWAP a, b` and `PRINT a; b`
- **THEN** it prints ` 2  1 `, as before this change

### Requirement: The copy is made at every call
The copy of an argument SHALL be made at every call, also where the procedure's body stores nothing into the
parameter. A change made to the caller's value during the call SHALL not show in the parameter. The copy of
a string, an array, a user type, a list or a map given as a variable, an element or a member SHALL be made when
the procedure starts, after every argument of the call is evaluated. In the edition `next` the parameter SHALL
instead hold the value the argument had when its turn came, so a FUNCTION called in a later argument does not
change it. A `BYREF` argument SHALL still pass the variable itself.

#### Scenario: The caller's value changed during the call
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `DIM SHARED g(1 TO 3) AS LONG` with 1 in `g(1)`,
  `SUB Look (a() AS LONG)` that stores 9 into `g(1)` and then prints `a(1)`, and the line `Look g()`
- **THEN** it prints ` 1`: the parameter is a copy taken at the call

#### Scenario: A later argument changes the variable, in next
- **WHEN** `Show(q, Change)` runs in `next`, where `q` is a record, an array, a list, a map or a string, FUNCTION `Change`
  changes it, and `Show` prints what its first parameter holds
- **THEN** it prints what `q` held before `Change` ran

#### Scenario: A later argument changes a BYREF argument
- **WHEN** `Show(BYREF t, Change)` runs in `next`, where `t` is `"old"` and `Change` sets it to `"new"`
- **THEN** `Show` sees `new`

### Requirement: BYREF parameters and arguments
Where `PARAMS` is on, a parameter of a SUB or FUNCTION MAY be written `BYREF name[suffix][()] [AS type]`. A
call SHALL then write `BYREF` before that argument, and the procedure SHALL work on the caller's variable:
a store into the parameter changes it. `BYVAL` in the header of a BASIC procedure SHALL stay a compile
error.

#### Scenario: A number
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `SUB Bump (BYREF x AS LONG)` with `x = x + 1`, and the
  lines `n& = 1`, `Bump BYREF n&` and `PRINT n&`
- **THEN** it prints ` 2`

#### Scenario: An array filled by a SUB
- **WHEN** such a file holds `SUB Fill (BYREF a() AS LONG)` that stores 7 into `a(1)`, and the lines
  `Fill BYREF v&()` and `PRINT v&(1)`
- **THEN** it prints ` 7`

#### Scenario: A record and a list
- **WHEN** such a file, with `COLLECTIONS` on too, passes a record `q` to `SUB Move (BYREF p AS Point)` and
  a list `nums` to `SUB Grow (BYREF l AS LIST OF LONG)`, each with `BYREF` at the call
- **THEN** `q.x` is 1 higher and `nums.Count` is 1 higher afterwards

#### Scenario: In a FUNCTION, with parentheses
- **WHEN** such a file holds `FUNCTION Take% (BYREF left AS LONG)` that subtracts 1 from `left` and gives 1,
  and the lines `n& = 5`, `t% = Take%(BYREF n&)` and `PRINT n&`
- **THEN** it prints ` 4`

#### Scenario: Beside copies
- **WHEN** such a file holds `SUB Both (a AS LONG, BYREF b AS LONG)` that adds 1 to each, called as
  `Both m&, BYREF n&` with 1 in each variable
- **THEN** `m&` holds 1 and `n&` holds 2

#### Scenario: BYVAL in a BASIC header
- **WHEN** such a file holds `SUB Bump (BYVAL x AS LONG)`
- **THEN** the compile fails at that line

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds `SUB Bump (BYREF x AS LONG)`
- **THEN** the compile fails at that line with the same error as before this change

### Requirement: What a BYREF argument may be
A `BYREF` argument SHALL be a variable, an array element, a member of a record, or a whole array written
with `()`, of the parameter's type. Any other argument SHALL be a compile error at the argument: a number or
another expression, and a variable of another type, whose message SHALL name both types.

#### Scenario: An element and a member
- **WHEN** a file with `$EXTENSIONS:PARAMS` and `SUB Bump (BYREF x AS LONG)` that adds 1 to `x` holds
  `Bump BYREF v&(2)` and `Bump BYREF q.x`, where `q.x` is a `LONG`
- **THEN** each is 1 higher afterwards

#### Scenario: A number as the argument
- **WHEN** such a file holds `Bump BYREF 5`
- **THEN** the compile fails at the argument

#### Scenario: A variable of another type
- **WHEN** such a file holds `Bump BYREF k%`, where `k%` is an `INTEGER`
- **THEN** the compile fails at the argument, and the message names `INTEGER` and `LONG`

### Requirement: A fixed-length string as a BYREF argument
A `STRING * n` variable, element or member SHALL be accepted as the `BYREF` argument of a `STRING` parameter,
one written `STRING * n` included, which is a `STRING`. The procedure's stores SHALL reach it cut and padded,
as without the mark (`verification\v21_c_fixed_args`).

#### Scenario: A fixed-length string
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `SUB Five (BYREF s AS STRING * 5)` that stores
  `"12345678"` in `s`, and the line `Five BYREF fx`, where `fx` is a `STRING * 5`
- **THEN** `fx` is `12345` afterwards

### Requirement: The header and the call agree on BYREF
Where `PARAMS` is on, an argument without `BYREF` for a parameter that has it SHALL be a compile error at
the argument that names the parameter. An argument with `BYREF` for a parameter that has none SHALL be a
compile error at the marker.

#### Scenario: The marker missing at the call
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `SUB Bump (BYREF x AS LONG)` and the line `Bump n&`
- **THEN** the compile fails at `n&`, and the message says the parameter `x` is `BYREF` and how to write
  the call

#### Scenario: The marker where the parameter has none
- **WHEN** such a file holds `SUB Show (x AS LONG)` and the line `Show BYREF n&`
- **THEN** the compile fails at `BYREF`

### Requirement: Procedures and calls in files with different settings
How a procedure takes its arguments SHALL be decided by the file that defines it. A file where `PARAMS` is
on SHALL write `BYREF` at a call exactly where the procedure's header has it, also for a procedure of
another file. A procedure defined in a file where `PARAMS` is off has no `BYREF` parameter, and SHALL take
its arguments as before from every caller.

#### Scenario: An old procedure called from a new file
- **WHEN** a module file with `PARAMS` off exports `SUB Bump (x AS LONG)` that adds 1 to `x`, and a file
  with `PARAMS` on imports it and holds `n& = 1`, `Bump n&` and `PRINT n&`
- **THEN** it prints ` 2`: the procedure's own file decides

### Requirement: A call from a file where PARAMS is off
A file where `PARAMS` is off SHALL call a procedure with a `BYREF` parameter with a plain argument, which
SHALL be a variable, an element, a member or a whole array written with `()`, of the parameter's type. Any
other argument SHALL be the compile error of "What a BYREF argument may be". Its arguments for the
procedure's other parameters SHALL be copies.

#### Scenario: A new procedure called from an old file
- **WHEN** a module file with `PARAMS` on exports `SUB Bump (BYREF x AS LONG)` and `SUB Show (x AS LONG)`
  that each add 1 to `x`, and a file with `PARAMS` off imports it and holds `n& = 1`, `Show n&`, `Bump n&`
  and `PRINT n&`
- **THEN** it prints ` 2`: `Show` changed a copy, and `Bump` changed `n&`

#### Scenario: An expression from an old file
- **WHEN** a file with `PARAMS` off imports that `Bump` and holds `Bump n& + 1`
- **THEN** the compile fails at the argument

#### Scenario: A whole array from an old file
- **WHEN** a module file with `PARAMS` on exports `SUB Fill (BYREF a() AS LONG)` that stores 7 into `a(1)`,
  and a file with `PARAMS` off imports it and holds `Fill v&()` and `PRINT v&(1)`
- **THEN** it prints ` 7`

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
