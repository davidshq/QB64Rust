# The order of evaluation

Where the order in which parts of a statement are computed could change what a program does, QB64Rust computes them in
the order QB64pe's Windows build does, on every platform. The edition `next` has a simpler rule of its own.

The pages of this area: [_ANDALSO](../entries/_andalso.md), [_ORELSE](../entries/_orelse.md),
[_IIF](../entries/_iif.md), [SELECT CASE](../entries/select-case.md), [SWAP](../entries/swap.md),
[FIELD](../entries/field.md).

## The order in the edition next

In the edition [`next`](editions.md) each part of a statement is computed once, where it stands, from left to right, and the
store comes last. So `a(F(1)) = F(2)` calls `F(1)`, then `F(2)`, and then stores. It is the same for a record's member, an
item of a list or a map, and both sides of `SWAP`.
<!-- src: crates\driver\tests\it\source_order.rs -->

A variable has the value it holds when its turn comes. A FUNCTION called later in the statement does not change that value,
also when it is a string, a record or an array passed to a procedure:

```qb64
$CONSOLE:ONLY
DIM SHARED t AS STRING
t = "old"
PRINT t + Change("new")
PRINT t
SYSTEM

FUNCTION Change (s AS STRING) RETURNS STRING
    t = s
    RETURN "!"
END FUNCTION
```

It prints `old!` and then `new`. In the edition `qb64pe` the first line is `new!`. A `BYREF` argument passes the variable
itself, so the procedure sees what a later argument stored in it.
<!-- src: crates\driver\tests\it\source_order.rs -->

When an index of the target is out of range, the value is not computed: in `score(9) = F(1)`, where `score` has no element
9, error 9 is raised and `F` is not called.
<!-- src: crates\driver\tests\it\source_order.rs -->

## The order in the edition qb64pe

The arguments of a call, the operands of an operator, the indexes of an element and the two sides of a string
assignment are computed in the order of QB64pe's C++, which is not always left to right.
<!-- src: language/evaluation-order "Parts are evaluated in the Windows build's order on every platform" -->

The order matters where a part calls a FUNCTION or a built-in that changes the program's state, or where two parts can
each raise an error.
<!-- src: language/evaluation-order "Which parts the order applies to" -->

QB64pe's Linux build often computes them right to left instead, so one program can print other results there:
`_ASSERT f(1), g$("never")` calls `g$` before `f` on Linux. QB64Rust's Linux build keeps the Windows order
(`DIVERGENCES-QB64PE.md` D-060).
<!-- src: D-060 -->

## Parts computed only when needed

The right side of `_ANDALSO` and `_ORELSE`, and the branch of `_IIF` not chosen, are computed only when needed. Each
item of a `PRINT` is computed after the one before it is printed.
<!-- src: language/evaluation-order "Orders the C++ already fixes stay as they are" -->
