# Compound assignment

`n += 1` adds 1 to `n`. It is short for `n = n + (1)`, and names the target once. `-=` subtracts and `*=`
multiplies. These statements are a language extension, `OPASSIGN`: a file turns it on with `$EXTENSIONS:OPASSIGN`,
and the edition `next` turns it on ([Language extensions](extensions.md)).

The pages of this area: [LET](../entries/let.md), [$EXTENSIONS](../entries/meta-extensions.md).

## The three statements

```text
[LET] target += value
[LET] target -= value
[LET] target *= value
```

Each stores what the long form stores: `t += v` is `t = t + (v)`, and the same with `-` or `*`. The operation has
the types, the conversion to the target's type and the run-time errors of that assignment. So `k *= 1.5` with an
`INTEGER` `k` of 3 stores 4, as `k = k * 1.5` does, and `s$ += "cd"` joins text.
<!-- src: language/compound-assignment "Compound assignment" -->

The value is one operand: `n *= 3 + 4` multiplies by 7.
<!-- src: language/compound-assignment "Compound assignment" -->

The two characters stand together. `n + = 1` is an error.
<!-- src: language/compound-assignment "Compound assignment" -->

```qb64
$EXTENSIONS:OPASSIGN
DIM n AS LONG
n = 5
n += 2
n -= 1
n *= 3
PRINT n
```

prints ` 18`.
<!-- src: language/compound-assignment "Compound assignment" -->

## The target

The target is any place a plain assignment stores into: a variable, an array element, a record's member, or an
item of a list or a map (`names[0] += 1`, with `COLLECTIONS` on).
<!-- src: language/compound-assignment "The targets of a compound assignment" -->

The target is found once. Its indexes and keys are evaluated once, before the value, left to right. A FUNCTION
called in an index is called once, and `a(NextSlot%) += 5` adds to the element it chose. If the value changes a
variable of the index, the element was already chosen: with `i% = 1`, `a(i%) += Bump%(i%)` adds to `a(1)` even
when `Bump%` changes `i%` to 2.
<!-- src: language/compound-assignment "The target of a compound assignment is evaluated once" -->

This differs from the long form written out. `a(NextSlot%) = a(NextSlot%) + 5` calls `NextSlot%` twice.
<!-- src: language/compound-assignment "The target of a compound assignment is evaluated once" -->

## Errors

These are compile errors at the line:

- Inside a FUNCTION, its own name as the target (`Total& += 1` in `FUNCTION Total&`). On the right of `=` the name
  calls the FUNCTION, so the long form would call it again. The message says to add to a variable and assign the
  variable to the name. A result named after `RETURNS` is a variable, not the name, and may be a target, the
  first too (`first += 1`).
  <!-- src: language/compound-assignment "Where a compound assignment is refused" -->
- A target that a plain assignment refuses, with that assignment's error: a constant, a whole array `a()`.
  <!-- src: language/compound-assignment "Where a compound assignment is refused" -->
- A type the operation does not have, with the long form's error: `s$ -= "a"` is "this operator cannot be used on
  strings".
  <!-- src: language/compound-assignment "Compound assignment" -->
- A target of an enum type, with the error of `c = c + 1`: an enum's value is no number.
  <!-- src: tests\frontend\opassign_errors.bas -->
- A `MID$(…)` or `ASC(…)` target. Write the statement in full.
  <!-- src: tests\frontend\opassign_errors.bas -->
- Any compound assignment in a file where `OPASSIGN` is off: the line is the error it was before the extension.
  <!-- src: language/compound-assignment "Compound assignment" -->

## Differences

QB64pe has no compound assignment. A file with `OPASSIGN` on is no QB64pe program
([Language extensions](extensions.md)).
<!-- src: D-085 -->
