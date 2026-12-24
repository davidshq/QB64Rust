# FUNCTION

`FUNCTION … END FUNCTION` defines a procedure that gives a value. The program calls it in an expression, as
`Twice&(21)`, and the function sets its result by assigning to its own name.

## Syntax

```text
FUNCTION name[suffix] [(parameter [, parameter]...)] [STATIC]
    statements
    name = value
END FUNCTION
```

With the language extension `ENUM`, `COLLECTIONS` or `RETURNVALUE`, the second form; with `RETURNVALUE`, the third and
`RETURN`:

```text
FUNCTION name [(parameter [, parameter]...)] RETURNS type
FUNCTION name [(parameter [, parameter]...)] RETURNS (result AS type, result AS type [, ...])
    RETURN value [, value]...
END FUNCTION

target, target [, target]... = name(arguments)
```

## Behavior

The result's type is given by the name's suffix, of any numeric type or `$`, or else by the default type of the
name. `name$n` gives a string of exactly n bytes, cut or padded with spaces.
<!-- src: language/procedures "Procedure definitions"; tests\reference\examples\function_1 -->

In the edition `next` the type is written, by a suffix or by `RETURNS` (below): a FUNCTION with neither is a compile
error, and so is one with the name of a SUB.
<!-- src: compiler/editions "Forms the next edition leaves out"; crates\driver\tests\it\editions.rs -->

Inside the FUNCTION, assigning to its name, with or without the suffix, sets the result. Any other use of the name is
a call. A FUNCTION left before its result is set, by `EXIT FUNCTION` or its end, returns 0 or an empty string.
<!-- src: language/procedures "Calls" -->

A FUNCTION without parameters is called by its name alone. It may be called above its definition in the file.
<!-- src: language/procedures "Calls"; language/procedures "Procedure definitions" -->

`END SUB` may close a FUNCTION, as in QB64pe, and the FUNCTION still returns its result. In the edition `next` it
is an error: "`END SUB` closes a FUNCTION: write `END FUNCTION`".
<!-- src: language/procedures "Procedure definitions"; compiler/editions "Forms the next edition leaves out"; verification\v100_a1_end_of_other_kind -->

The parameters work as a SUB's do: a variable passed plainly with the parameter's type is passed by reference.
<!-- src: language/procedures "Argument passing" -->

With the language extension `PARAMS`, which the edition `next` turns on, a FUNCTION defined in the file gets a
copy of each argument, a whole array included. A parameter written `BYREF x AS LONG` shares the caller's variable,
and the call marks that argument too: `t = Bigger(BYREF n&)` ([BYREF](byref.md)).
<!-- src: tests\frontend\params_ir.bas; tests\frontend\params_errors.bas -->

A FUNCTION's result is printed with its own type: `PRINT twice&(n)` prints a LONG.
<!-- src: language/procedures "Calls" -->

Each call's result is its own value, also for two calls of a `$n` FUNCTION in one expression.
<!-- src: language/procedures "Procedure definitions"; D-014 -->

With the language extension `ENUM`, a FUNCTION may return a value of an enum, named after the parameter list:
`FUNCTION Mix (a AS Hue) RETURNS Hue` ([`ENUM`](enum.md)).
<!-- src: language/enums "The enum is a type"; verification\v81_e1_enum_values_names -->

With the language extension `COLLECTIONS` or `RETURNVALUE`, the result's type is written after the parameter
list with `RETURNS`, and may be any type a variable may have: a number, `STRING`, a `TYPE`, an enum, a list or a
map, as `FUNCTION Pair (a AS STRING, b AS STRING) RETURNS LIST OF STRING`. The name then has no suffix. There,
`AS` in place of `RETURNS` is an error that names the form to write. Inside the FUNCTION its name is the
result's variable, so `Pair.Add a` and `Origin.x = 3` change the result. Each call gives a new value. A result that is a record, a
list or a map is taken whole: it is assigned to a variable, an element, a member or an item, or looped over
after `IN` of `FOR EACH` ([`LIST`](list.md)). A list or map result may also be passed as an argument, as a
copy. A record result may not: a `TYPE` parameter takes only a variable, an element or a member, so store
the result in a variable first.
<!-- src: language/collections "A FUNCTION's result written with RETURNS"; language/collections "An operation is used on a place"; verification\v85_f1_function_results -->

With the language extension `RETURNVALUE`, which the edition `next` turns on, `RETURN value` sets the result
and leaves the FUNCTION, as an assignment to its name and `EXIT FUNCTION` would. The value is converted to the
result's type as an assignment converts it. `RETURN` may stand in a loop, a `SELECT CASE` or a single-line
`IF`. Assigning to the name and `EXIT FUNCTION` still work beside it.
<!-- src: tests\frontend\returnvalue_check.bas; crates\driver\tests\it\editions.rs -->

A FUNCTION may have several results, named in parentheses after `RETURNS`:
`FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)`. Each result is a
variable of the FUNCTION under its name, of any type a variable may have but `STRING * n`, and is 0 or empty
when the FUNCTION starts. `RETURN a \ b, a MOD b` gives them all, in order: every value is evaluated before
any result is set, so `RETURN remainder, quotient` swaps them. A FUNCTION left by `EXIT FUNCTION` or its end
gives the results as they stand.
<!-- src: tests\frontend\returnvalue_check.bas; crates\driver\tests\it\modules.rs -->

Such a FUNCTION is called only by a statement that takes all its results: `q, r = DivMod(17, 5)`. The first
target is a variable or a record's member; a further one may also be an array element or an item of a list or a
map ([`LET`](let.md)). A line that starts with an element, as `v(1), r = DivMod(17, 5)`, is read as a call of a
SUB `v`. After the call, the targets are stored from left to right, each converted as an assignment
converts, so `m, n = Swap(m, n)` exchanges two variables. A module's FUNCTION is taken the same way,
`q, r = Words.DivMod(17, 5)`.
<!-- src: tests\frontend\returnvalue_check.bas; crates\driver\tests\it\modules.rs -->

## Errors

These are compile errors:

- A string argument for a number parameter, or the reverse: "a number is required for this parameter of a
  FUNCTION".
  <!-- src: language/procedures "Calls" -->
- A FUNCTION used as a statement: "the FUNCTION `f` cannot stand as a statement".
  <!-- src: language/procedures "A program FUNCTION as a statement" -->
- A user type as the result, without the language extension `COLLECTIONS` or `RETURNVALUE`.
  <!-- src: language/procedures "User-type parameters" -->
- A suffix and `RETURNS` both, as `FUNCTION Twice& (n AS LONG) RETURNS LONG`: "a FUNCTION's type is given by a
  suffix on its name or by `RETURNS`, not both". Without `ENUM`, `COLLECTIONS` or `RETURNVALUE`, `AS` after the
  parameter list: "a FUNCTION's type is given by a suffix on its name, not by `AS`". With one of them, `AS`
  there: "a FUNCTION's result is written `RETURNS LONG`, not `AS LONG`".
  <!-- src: language/collections "A FUNCTION's result written with RETURNS"; tests\frontend\coll_result_errors.bas; tests\frontend\coll_result_off_errors.bas; tests\frontend\coll_returns_as_errors.bas; tests\frontend\enum_type_errors.bas -->
- With `RETURNVALUE`: a result list with one result, "one result is written `RETURNS type`; a list in
  parentheses holds two or more"; a result with no name or no type, "each result needs a name and a type:
  `RETURNS (name AS type, name AS type)`"; a result named as a parameter, "`a` is a parameter's name; a result
  needs a name of its own"; two results of one name, "`a` names two results; each result needs a name of its
  own".
  <!-- src: tests\frontend\returnvalue_header_errors.bas -->
- With `RETURNVALUE`: a bare `RETURN` in a FUNCTION, "`RETURN` in a FUNCTION gives its result: `RETURN value`;
  `EXIT FUNCTION` leaves without one"; as many values as the FUNCTION has results, else "`DivMod` returns 2
  values, not 3"; an assignment to the name of a FUNCTION with several results, "`DivMod` has several results:
  assign to their names, or give them all with `RETURN`".
  <!-- src: tests\frontend\returnvalue_errors.bas -->
- With `RETURNVALUE`: a FUNCTION with several results called in an expression, "`DivMod` returns 2 values, so
  only a statement that takes them may call it, as `a, b = DivMod(…)`"; a count of targets other than its
  results; and targets given a value that is no such call, "`Bump&` is no FUNCTION with several results, so it
  cannot give values to `a, b = …`".
  <!-- src: tests\frontend\returnvalue_errors.bas -->
- An operation, a member or an item of a record, list or map result, as `PRINT Pair("x", "y").Count`: "an item
  or an operation is taken from a variable: store this value in a variable first". Such a result anywhere a
  whole value is not taken, as `PRINT Pair("x", "y")`: "`Pair("x", "y")` gives a new `LIST OF STRING`: store it
  in a variable first".
  <!-- src: language/collections "An operation is used on a place"; tests\frontend\coll_result_errors.bas -->
- A call of a `$n` FUNCTION with another length, as `f$4` for `f$5`.
  <!-- src: language/procedures "Procedure definitions"; verification\v21_x49_fixed_function_length -->

## Differences

From QB64pe: two calls of a `$n` FUNCTION in one expression share their result there, so `fs$5("ab") + fs$5("cd")`
gives `cd   cd   `. QB64Rust gives `ab   cd   ` (`DIVERGENCES-QB64PE.md` D-014).
<!-- src: D-014 -->

From QuickBASIC 4.5: any name starting with `FN` is a call of a `DEF FN` there, so a variable `fnx` is an error. In
QB64Rust, as in QB64pe, it is an ordinary variable (`DIVERGENCES-QB45.md` Q-057).
<!-- src: Q-057; verification\qb45\q45_compile_rules -->

From QuickBASIC 4.5: `END SUB` closing a FUNCTION is "END SUB/FUNCTION without SUB/FUNCTION" there. QB64Rust
accepts it outside the edition `next`, as QB64pe (`DIVERGENCES-QB45.md` Q-070).
<!-- src: Q-070; verification\qb45\q45_end_and_declare_unchecked -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:function_1 -->
```qb64
PRINT "Twice 21 is"; Twice&(21)
PRINT "The larger of 3 and 8 is"; Larger(3, 8)
PRINT "["; Pad$("ab", 5); "]"
END

FUNCTION Twice& (a AS LONG)
    Twice& = a * 2
END FUNCTION

FUNCTION Larger (a, b)
    IF a > b THEN Larger = a ELSE Larger = b
END FUNCTION

FUNCTION Pad$ (s AS STRING, w AS INTEGER)
    Pad$ = s + SPACE$(w - LEN(s))
END FUNCTION
```

Output:

```text
Twice 21 is 42 
The larger of 3 and 8 is 8 
[ab   ]

Press any key to continue
```
<!-- end generated -->

## See also

[`SUB`](sub.md), [`DECLARE`](declare.md), [`EXIT`](exit.md), [`STATIC`](static.md).
