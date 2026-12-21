# DECLARE

`DECLARE SUB` and `DECLARE FUNCTION` lines announce a procedure before its definition. QuickBASIC needed them; in
QB64Rust they are accepted and change nothing. `DECLARE LIBRARY`, for C functions, has its own page.

## Syntax

```text
DECLARE SUB name [(parameter [, parameter]...)]
DECLARE FUNCTION name[suffix] [(parameter [, parameter]...)] [AS type]

parameter:  name [AS type]  |  name AS ANY
```

## Behavior

A `DECLARE` line is accepted and otherwise ignored. Calls are checked against the procedure's
definition, not against the `DECLARE`: a `DECLARE` that disagrees with the definition, or names a procedure that
does not exist, is not an error.
<!-- src: language/procedures "DECLARE lines"; tests\reference\examples\declare_1 -->

Nothing after the procedure's name is checked, as QB64pe skips the line whole. QuickBASIC's `SEG`, a type that no
`TYPE` names, a different count of parameters and unbalanced parentheses all compile:
`DECLARE SUB Count (SEG e AS NoSuchType, BYVAL n)` for `SUB Count (n)`. On the `SUB` or `FUNCTION` line itself
they are errors.
<!-- src: language/procedures "DECLARE lines"; verification\v100_a2_declare_unchecked; verification\v100_x1_seg_in_sub_params -->

In the edition `next` a `DECLARE SUB` or `DECLARE FUNCTION` line is a compile error: a procedure is known in the whole
program without it ([Editions](../chapters/editions.md#forms-that-next-leaves-out)).
<!-- src: compiler/editions "Forms the next edition leaves out" -->

`AS ANY` may stand for a parameter's type, as in QuickBASIC programs: `DECLARE SUB inner (z AS ANY)`.
<!-- src: language/procedures "DECLARE lines"; verification\v61_p1_type_chain -->

`ALIAS name` in a `DECLARE` line outside `DECLARE LIBRARY` is accepted and changes nothing.
<!-- src: language/procedures "ALIAS in a DECLARE line"; verification\v57_a01_alias_quoted -->

So is QuickBASIC's `CDECL` after the name, before an `ALIAS` if there is one: `DECLARE SUB s CDECL (x AS INTEGER)`.
So is `BYVAL` before a parameter: `DECLARE SUB s (BYVAL x AS INTEGER)`. The `SUB` itself still takes its arguments
as its own line says.
<!-- src: language/procedures "DECLARE lines"; verification\v82_s4c_cdecl; verification\v82_s4d_declare_byval -->

An `AS type` after a stray comma, `idx, AS LONG`, is taken as the clause of the parameter before it.
<!-- src: language/procedures "DECLARE lines"; verification\v70_e1_declare_stray_comma -->

`AS type` after a `DECLARE FUNCTION`'s parameters is accepted and ignored, like the rest of the line:
`DECLARE FUNCTION Half (x AS LONG) AS _UNSIGNED _INTEGER64` declares nothing, and `Half` keeps the type its
`FUNCTION` line gives it. On the `FUNCTION` line itself, the type is given only by a suffix on the name.
<!-- src: language/procedures "DECLARE lines"; verification\v79_a1_declare_function_as; verification\v79_a2_function_as_type -->

## Differences

From QuickBASIC 4.5: a `DECLARE` whose parameters disagree with the SUB or FUNCTION is "Parameter type mismatch"
there. QB64Rust accepts it, as QB64pe (`DIVERGENCES-QB45.md` Q-059). So is a `DECLARE` that QuickBASIC cannot
read, with a type no `TYPE` names ("TYPE not defined") or unbalanced parentheses ("Formal parameter specification
illegal") (Q-069).
<!-- src: Q-059; Q-069; verification\qb45\q45_compile_rules; verification\qb45\q45_end_and_declare_unchecked -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:declare_1 -->
```qb64
DECLARE SUB Report (title AS STRING, n AS INTEGER)
DECLARE FUNCTION Square& (x AS LONG)
CALL Report("Squares", 3)
END

SUB Report (title AS STRING, n AS INTEGER)
    PRINT title
    FOR i& = 1 TO n
        PRINT i&; Square&(i&)
    NEXT i&
END SUB

FUNCTION Square& (x AS LONG)
    Square& = x * x
END FUNCTION
```

Output:

```text
Squares
 1  1 
 2  4 
 3  9 

Press any key to continue
```
<!-- end generated -->

## See also

[`SUB`](sub.md), [`FUNCTION`](function.md), [`DECLARE LIBRARY`](declare-library.md).
