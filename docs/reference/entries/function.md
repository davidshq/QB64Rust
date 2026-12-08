# FUNCTION

`FUNCTION … END FUNCTION` defines a procedure that gives a value. The program calls it in an expression, as
`Twice&(21)`, and the function sets its result by assigning to its own name.

## Syntax

```text
FUNCTION name[suffix] [(parameter [, parameter]...)] [STATIC | AS type]
    statements
    name = value
END FUNCTION
```

## Behavior

The result's type is given by the name's suffix, of any numeric type or `$`, or else by the default type of the
name. `name$n` gives a string of exactly n bytes, cut or padded with spaces.
<!-- src: language/procedures "Procedure definitions"; tests\reference\examples\function_1 -->

Inside the FUNCTION, assigning to its name, with or without the suffix, sets the result. Any other use of the name is
a call. A FUNCTION left before its result is set, by `EXIT FUNCTION` or its end, returns 0 or an empty string.
<!-- src: language/procedures "Calls" -->

A FUNCTION without parameters is called by its name alone. It may be called above its definition in the file.
<!-- src: language/procedures "Calls"; language/procedures "Procedure definitions" -->

The parameters work as a SUB's do: a variable passed plainly with the parameter's type is passed by reference.
<!-- src: language/procedures "Argument passing" -->

A FUNCTION's result is printed with its own type: `PRINT twice&(n)` prints a LONG.
<!-- src: language/procedures "Calls" -->

Each call's result is its own value, also for two calls of a `$n` FUNCTION in one expression.
<!-- src: language/procedures "Procedure definitions"; D-014 -->

With the language extension `ENUM`, a FUNCTION may return a value of an enum, named after the parameter list:
`FUNCTION Mix (a AS Hue) AS Hue` ([`ENUM`](enum.md)).
<!-- src: language/enums "The enum is a type"; verification\v81_e1_enum_values_names -->

With the language extension `COLLECTIONS`, the type after the parameter list may be any type a variable may
have: a number, `STRING`, a `TYPE`, an enum, a list or a map, as `FUNCTION Pair (a AS STRING, b AS STRING) AS
LIST OF STRING`. The name then has no suffix. Inside the FUNCTION its name is the result's variable, so
`Pair.Add a` and `Origin.x = 3` change the result. Each call gives a new value. A result that is a record, a
list or a map is taken whole: it is assigned to a variable, an element, a member or an item, or looped over
after `IN` of `FOR EACH` ([`LIST`](list.md)). A list or map result may also be passed as an argument, as a
copy. A record result may not: a `TYPE` parameter takes only a variable, an element or a member, so store
the result in a variable first.
<!-- src: language/collections "A FUNCTION's result written with AS"; language/collections "An operation is used on a place"; verification\v85_f1_function_results -->

## Errors

These are compile errors:

- A string argument for a number parameter, or the reverse: "a number is required for this parameter of a
  FUNCTION".
  <!-- src: language/procedures "Calls" -->
- A FUNCTION used as a statement: "the FUNCTION `f` cannot stand as a statement".
  <!-- src: language/procedures "A program FUNCTION as a statement" -->
- A user type as the result, without the language extension `COLLECTIONS`.
  <!-- src: language/procedures "User-type parameters" -->
- A suffix and `AS` both, as `FUNCTION Twice& (n AS LONG) AS LONG`: "a FUNCTION's type is given by a suffix on
  its name or by `AS`, not both". Without `COLLECTIONS` or `ENUM`, `AS` after the parameter list: "a FUNCTION's
  type is given by a suffix on its name, not by `AS`".
  <!-- src: language/collections "A FUNCTION's result written with AS"; tests\frontend\coll_result_errors.bas; tests\frontend\coll_result_off_errors.bas -->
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
