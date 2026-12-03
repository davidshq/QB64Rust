# Make random numbers

The program rolls ten dice, picks a number from 1 to 100, and picks a color from a list at random.

<!-- begin generated: recipe:random-numbers -->
```qb64
DIM i AS INTEGER
DIM colors(1 TO 4) AS STRING
colors(1) = "red": colors(2) = "green": colors(3) = "blue": colors(4) = "yellow"

' A fixed seed gives the same numbers on every run, which suits a test.
' A game uses RANDOMIZE TIMER instead, for new numbers each run.
RANDOMIZE 2026

PRINT "Ten dice:";
FOR i = 1 TO 10
    PRINT Roll(1, 6);
NEXT
PRINT

PRINT "A number from 1 to 100:"; Roll(1, 100)
PRINT "A random color: "; colors(Roll(1, 4))
SYSTEM

' A whole number from low to high, each as likely as the others.
FUNCTION Roll% (low AS INTEGER, high AS INTEGER)
    Roll% = low + INT(RND * (high - low + 1))
END FUNCTION
```

Output:

```text
Ten dice: 2  1  6  6  1  2  3  5  3  5 
A number from 1 to 100: 40 
A random color: blue
```
<!-- end generated -->

## How it works

[`RND`](../../reference/entries/rnd.md) gives a number from 0 up to, but not including, 1. Multiplying it by the
number of possible results and taking [`INT`](../../reference/entries/int.md) gives a whole number from 0 to one
less than that. The function `Roll` adds `low`, so `Roll(1, 6)` gives 1 to 6, each as often as the others.

A random entry of a list is the entry at a random position: `colors(Roll(1, 4))`.

## Tips

[`RANDOMIZE`](../../reference/entries/randomize.md) with a fixed number, as here, gives the same numbers on every
run, which helps when looking for a mistake. Without any `RANDOMIZE`, every run gets the same numbers too. A game
uses `RANDOMIZE TIMER` once at its start, so that each run gets new numbers.
<!-- src: language/builtin-statements "RANDOMIZE"; verification\v22_d_random -->
