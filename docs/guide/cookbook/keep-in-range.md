# Keep a value in range

The program keeps a player's health from 0 to 100 however it changes, then shows `_MIN` and `_MAX` holding a value
on one side.

<!-- begin generated: recipe:keep-in-range -->
```qb64
DIM health AS INTEGER, i AS INTEGER
DIM changes(1 TO 5) AS INTEGER
changes(1) = -30: changes(2) = -50: changes(3) = 45: changes(4) = 80: changes(5) = -120

' Health stays from 0 to 100, whatever happens to it.
health = 100
FOR i = 1 TO 5
    health = _CLAMP(health + changes(i), 0, 100)
    PRINT USING "Change #### makes health ###"; changes(i); health
NEXT

' _MIN and _MAX hold a value on one side only.
PRINT "At most 10:"; _MIN(25, 10)
PRINT "At least 0:"; _MAX(-4, 0)
SYSTEM
```

Output:

```text
Change  -30 makes health  70
Change  -50 makes health  20
Change   45 makes health  65
Change   80 makes health 100
Change -120 makes health   0
At most 10: 10 
At least 0: 0 
```
<!-- end generated -->

## How it works

[`_CLAMP`](../../reference/entries/_clamp.md)`(value, low, high)` gives `low` when the value is below it, `high`
when the value is above it, and the value itself otherwise. Writing the change and the limit in one line keeps
health from ever going past them, even for a moment.

[`_MIN`](../../reference/entries/_min.md) gives the smaller of its values, so `_MIN(x, 10)` is at most 10.
`_MAX` gives the larger, so `_MAX(x, 0)` is at least 0.

[`PRINT USING`](../../reference/entries/print-using.md) lines up the columns, as
[Format numbers](format-numbers.md) shows.

## Tips

In a `PRINT USING` pattern, a `,` straight after the `#` places puts commas between thousands, and a `-` straight
after them prints the minus sign at the end. To print either as text, keep a space or a word between it and the
`#` places.
<!-- src: language/print-using "Formats, as the runtime prints them"; verification\v82_s9_pairs_80 -->
