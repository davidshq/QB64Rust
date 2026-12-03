# Sort an array

The program reads eight scores into an array and sorts them from the smallest to the largest.

<!-- begin generated: recipe:sort-an-array -->
```qb64
DIM scores(1 TO 8) AS INTEGER
DIM i AS INTEGER, j AS INTEGER, value AS INTEGER

DATA 42,7,19,88,3,56,19,61
FOR i = 1 TO UBOUND(scores)
    READ scores(i)
NEXT

' Insertion sort: take each value in turn, and move the larger ones before it one place to the right.
FOR i = 2 TO UBOUND(scores)
    value = scores(i)
    j = i - 1
    DO WHILE j >= 1 _ANDALSO scores(j) > value
        scores(j + 1) = scores(j)
        j = j - 1
    LOOP
    scores(j + 1) = value
NEXT

FOR i = 1 TO UBOUND(scores)
    PRINT scores(i);
NEXT
PRINT
SYSTEM
```

Output:

```text
 3  7  19  19  42  56  61  88 
```
<!-- end generated -->

## How it works

[`DIM`](../../reference/entries/dim.md) makes an array of eight integers, numbered 1 to 8.
[`READ`](../../reference/entries/read.md) fills it from the [`DATA`](../../reference/entries/data.md) line, and
[`UBOUND`](../../reference/entries/ubound.md) gives the last number, so the loops need no 8 of their own.

The sort is an insertion sort. Each value from the second on is taken out, the larger values before it each
move one place to the right, and the value goes into the gap left. After step `i`, the first `i` values are in
order. Equal values, such as the two 19s, keep their order.

## Tips

The loop's condition uses [`_ANDALSO`](../../reference/entries/_andalso.md), not
[`AND`](../../reference/entries/and.md). `AND` always works out both sides, so when `j` reaches 0 it would read
`scores(0)`, which is outside the array, and stop the program with error 9, "Subscript out of range".
`_ANDALSO` skips the right side when the left side is false.
<!-- src: language/numeric-semantics "Logical operators"; verification\qb45\q45_and_short_circuit; language/arrays-and-types "Array elements" -->
