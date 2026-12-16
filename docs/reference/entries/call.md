# CALL

`CALL` runs a SUB: `CALL Show(1, 2)` is the same as `Show 1, 2`. With `CALL`, the arguments stand in parentheses.

## Syntax

```text
CALL name [(argument [, argument]...)]
name [argument [, argument]...]
```

## Behavior

`CALL name(args)` and `name args` both call the SUB with the arguments.
<!-- src: language/procedures "Calls" -->

The parentheses of `CALL` belong to the statement, so a variable written plainly inside them is still passed by
reference: `CALL bump(n)` changes `n`, as `bump n` does, where the SUB's file has `PARAMS` off (below).
<!-- src: language/procedures "Argument passing" -->

A variable in parentheses of its own is an expression, so the SUB gets a copy: `CALL bump((n))` and `bump (n)`
leave `n` as it was.
<!-- src: verification\v82_s9_pairs_80 -->

Where the SUB is defined in a file with the language extension `PARAMS` on, every argument is a copy, with or
without parentheses, and an argument whose parameter is `BYREF` is written `BYREF n`: `CALL bump(BYREF n)`
([BYREF](byref.md)).
<!-- src: tests\frontend\params_ir.bas -->

A built-in statement may follow `CALL` too: `CALL SWAP(s, t)`.
<!-- src: language/builtin-statements "A statement with a template after CALL" -->

With the language extension `CALLPARENS`, which the edition `next` turns on, `Show(1, 2)` without `CALL` means
what `CALL Show(1, 2)` means, and `Show 1, 2` is an error. `CALL` keeps its meaning there, so a file included by
programs with the extension on and off can use it ([Procedures](../chapters/procedures.md#calls-with-parentheses)).
<!-- src: language/procedures "A SUB call with parentheses"; language/procedures "A call without parentheses where they are required" -->

## Errors

These are compile errors:

- `CALL` of a name that is no SUB: "`CALL nosuch`: no SUB of this name".
  <!-- src: language/procedures "A statement that names no SUB" -->
- `CALL` of a FUNCTION.
  <!-- src: language/procedures "A program FUNCTION as a statement" -->

## Availability

<!-- begin generated: availability -->
Supported. All 114 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:call_1 -->
```qb64
CALL Show(1, 2)
CALL Show(3, 4)
END

SUB Show (a AS INTEGER, b AS INTEGER)
    PRINT "a ="; a; "b ="; b
END SUB
```

Output:

```text
a = 1 b = 2 
a = 3 b = 4 

Press any key to continue
```
<!-- end generated -->

## See also

[`SUB`](sub.md), [`FUNCTION`](function.md), [`DECLARE`](declare.md).
