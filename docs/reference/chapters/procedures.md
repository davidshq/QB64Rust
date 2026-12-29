# Procedures

A program is a main module and its SUBs and FUNCTIONs. A procedure has parameters, its own variables and labels, and
reaches the main module's variables only when they are shared.

The pages of this area: [SUB](../entries/sub.md), [FUNCTION](../entries/function.md), [CALL](../entries/call.md),
[DECLARE](../entries/declare.md), [SHARED](../entries/shared.md), [STATIC](../entries/static.md),
[DIM](../entries/dim.md).

## Defining and calling

`SUB name (params)` and `FUNCTION name (params)` may stand before or after the main module's code. A SUB is called
with `CALL name(args)` or `name args`; a FUNCTION in an expression, and inside it, assigning to its name sets the
result.
<!-- src: language/procedures "Procedure definitions"; language/procedures "Calls"; tests\reference\examples\call_1 -->

A FUNCTION's type is its name's suffix. With the language extension `COLLECTIONS` or `RETURNVALUE` it may instead
be written after the parameter list with `RETURNS`, as `FUNCTION Pair (a AS STRING, b AS STRING) RETURNS LIST OF
STRING`, with any type a variable may have, a `TYPE`, a list and a map included ([FUNCTION](../entries/function.md)).
With `ENUM` alone, an enum is written there the same way, as `RETURNS Hue`. Where any of the three is on, `AS`
after the parameter list is an error.
<!-- src: language/collections "A FUNCTION's result written with RETURNS"; verification\v85_f1_function_results -->

`DECLARE SUB` and `DECLARE FUNCTION` lines are accepted and change nothing; calls are checked against the definition.
In the edition `next` they are compile errors.
<!-- src: language/procedures "DECLARE lines"; compiler/editions "Forms the next edition leaves out" -->

## Calls with parentheses

With the language extension `CALLPARENS`, which the edition `next` turns on, a SUB is called as `Show(3, 4)`:
its name, then its arguments in parentheses. `CALL Show(3, 4)` still works, and a SUB with no parameters is
called as `Refresh()` or `Refresh`. This holds for a SUB of the program, of a module (`Words.Show(3, 4)`) and of
a `DECLARE LIBRARY` block, and for the operations of a list or a map written as statements
(`names.Add("Ann")`). Built-in statements keep their forms: `LOCATE 1, 2`, `KILL f$`.
<!-- src: language/procedures "A SUB call with parentheses"; language/procedures "Built-in statements keep their forms"; language/collections "An operation statement takes parentheses where CALLPARENS is on"; verification\v86_b1_call_forms -->

The parentheses belong to the call, as after `CALL`, so `Bump(n)` changes `n`. With the extension off, the same
line passes a copy, as in QB64pe, since the parentheses are then the argument's. The table is for a procedure
whose file has `PARAMS` off. Where `PARAMS` is on, as in the edition `next`, every unmarked argument is a copy,
and a procedure changes `n` only through `BYREF` on both the parameter and the argument
([Copied arguments and BYREF](#copied-arguments-and-byref)):

| Line | `CALLPARENS` off | `CALLPARENS` on |
|---|---|---|
| `Bump(n)` | a copy of `n` | `n` itself |
| `Bump((n))` | a copy | a copy |
| `Bump n` | `n` itself | an error |
| `CALL Bump(n)` | `n` itself | `n` itself |
| `Show(3, 4)` | an error | a call |
<!-- src: language/procedures "The parentheses of a call are not part of its argument"; language/procedures "CALLPARENS where it is off"; verification\v86_a3_one_in_parentheses; verification\v86_b3_reference_and_copy -->

Where the extension is on, a call whose arguments are not all inside one pair of parentheses is a compile error
that shows the line to write: "a call takes its arguments in parentheses: `Show(3, 4)`". The formatter's rewrite
`CallParens` changes a file's calls to the new form and keeps what each passes: `Bump (n)`, a copy, becomes
`Bump((n))`. A call with no arguments becomes `Refresh()`. With `CallKeyword` as well, each call has `CALL`:
`CALL Show(3, 4)`.
<!-- src: language/procedures "A call without parentheses where they are required"; compiler/format "Calls rewritten with parentheses"; tests\frontend\callparens_old_form_errors -->

## RETURN and several results

With the language extension `RETURNVALUE`, which the edition `next` turns on, `RETURN` leaves a procedure. In a
FUNCTION it gives the result first: `RETURN n * 2` does what `Twice = n * 2` and `EXIT FUNCTION` do. In a SUB a
bare `RETURN` does what `EXIT SUB` does ([FUNCTION](../entries/function.md), [SUB](../entries/sub.md)).
<!-- src: tests\frontend\returnvalue_check.bas -->

A FUNCTION may name several results after `RETURNS`, each a variable of the FUNCTION, and give them all with
`RETURN`:

```qb64
DIM q AS LONG, r AS LONG
q, r = DivMod(17, 5)
PRINT q; r

FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
    RETURN a \ b, a MOD b
END FUNCTION
```

The program prints ` 3  2`. Such a FUNCTION is called only by a statement that takes every result, as
`q, r = DivMod(17, 5)`. The targets are stored from left to right. Each is a variable, a member, an element or an
item. Where `CALLPARENS` is off, the first is a variable or a member, since `Show (1), x = 5` is then a call.
<!-- src: tests\frontend\returnvalue_check.bas; crates\driver\tests\it\modules.rs; crates\driver\tests\it\editions.rs -->

Where the extension is on, `GOSUB` and its forms are compile errors: a subroutine is a SUB
([GOSUB](../entries/gosub.md)).
<!-- src: tests\frontend\returnvalue_gosub_errors.bas -->

## Arguments

A variable written plainly, of exactly the parameter's type, is passed by reference: the procedure's stores change it.
Anything else, a variable in parentheses included, is passed as a copy. A procedure defined in a file with the
extension `PARAMS` on takes copies instead ([Copied arguments and BYREF](#copied-arguments-and-byref)).
<!-- src: language/procedures "Argument passing"; tests\reference\examples\sub_1 -->

An array parameter `a()` takes a whole array, and a user-type parameter a place of that type, both by reference.
<!-- src: language/procedures "Array parameters"; language/procedures "User-type parameters" -->

## Copied arguments and BYREF

With the language extension `PARAMS`, which the edition `next` turns on, a procedure gets a copy of each
argument and cannot change its caller's variables. A procedure that should change one says so twice: `BYREF`
before the parameter, and `BYREF` before the argument at each call ([BYREF](../entries/byref.md)).
<!-- src: tests\frontend\params_ir.bas; tests\frontend\params_errors.bas -->

```qb64
DIM total AS LONG, label AS STRING
total = 5
label = "count"
Bump BYREF total, label
PRINT label; total

SUB Bump (BYREF n AS LONG, s AS STRING)
    n = n + 1
    s = UCASE$(s)
END SUB
```

The program prints `count 6`: `total` is shared and changes, and `label` is copied and does not.
<!-- src: tests\reference\examples\byref_1; tests\frontend\params_ir.bas -->

The copy covers numbers, strings, records, lists, maps and whole arrays, and it is made at every call, a call
of the procedure by itself included. Parentheses around an argument change nothing, since it is a copy anyway.
A whole array arrives with the caller's bounds, and a `REDIM` of it inside changes only the copy; an array that
is not allocated arrives not allocated. In the edition `next` a copy cannot be resized, and a procedure that resizes the
caller's array has [`BYREF REDIM a()`](../entries/byref.md) in its header.
<!-- src: tests\frontend\params_ir.bas; verification\v97_e1_arrays.bas -->

In the edition `next` the copy holds what the argument was when its turn came: in `Show(t, Change())` the procedure gets `t`
as it was before `Change` ran. In the edition `qb64pe` a string, record, list, map or array is copied after all arguments
are computed, so `Change` can change it first ([The order of evaluation](evaluation-order.md)).
<!-- src: crates\driver\tests\it\source_order.rs -->

A `BYREF` argument is a variable, an array element, a record's member or a whole array, of the parameter's exact
type. A number, an expression, a value in parentheses and a variable of another type are compile errors, and so
are a missing mark and a mark where the parameter has none. `BYVAL` is no word of a SUB's or FUNCTION's header.
<!-- src: tests\frontend\params_errors.bas -->

The file that defines a procedure decides how its arguments are taken. A file with `PARAMS` off calls a
procedure with `BYREF` parameters by writing a plain variable there; a file with it on calls a procedure of a
file with it off as that file does.
<!-- src: tests\frontend\params_off_errors.bas; crates\driver\tests\it\modules.rs -->

A [`REF TYPE`](../entries/ref-type.md) record passed to a procedure is the caller's record, with no mark: the copy is
of the reference, so `c.cname = "Held"` inside changes the caller's city, and `c = other` does not change the
caller's variable. `BYREF` lets the procedure do that too.
<!-- src: verification\v98_a1_share.bas; verification\v98_c1_nothing.bas -->

## Names inside a procedure

Inside a procedure a name is, in this order: a parameter, the FUNCTION's result, a `STATIC` variable, a `SHARED` one,
a main-module variable declared with `DIM SHARED` earlier in the file, and otherwise a local variable.
<!-- src: language/procedures "Procedure scopes" -->

A variable or procedure may not take the name of a keyword or built-in without a suffix.
<!-- src: language/procedures "Reserved names" -->
