# Measure how long something takes

The program times a loop of a million steps.

<!-- begin generated: recipe:measure-time -->
```qb64
DIM start AS DOUBLE, elapsed AS DOUBLE, i AS LONG, total AS LONG

start = TIMER(0.001)

' The work to time.
FOR i = 1 TO 1000000
    total = total + i MOD 7
NEXT

elapsed = TIMER(0.001) - start
IF elapsed < 0 THEN elapsed = elapsed + 86400 ' the clock passed midnight

PRINT "The total is"; total
' A real program would print the time itself: PRINT "It took"; elapsed; "seconds."
' The test prints only whether it was quick, since the time differs from run to run.
IF elapsed < 5 THEN PRINT "It took less than 5 seconds." ELSE PRINT "It took 5 seconds or more."
SYSTEM
```

Output:

```text
The total is 2999998 
It took less than 5 seconds.
```
<!-- end generated -->

## How it works

[`TIMER`](../../reference/entries/timer.md)`(0.001)` gives the seconds since midnight, to the thousandth of a
second. The program reads it before and after the work, and the difference is the time the work took. It is kept
in a `DOUBLE`.

At midnight `TIMER` goes back to 0. When the work runs across midnight, the difference comes out negative, and
adding 86400, the seconds in a day, puts it right.

The test prints only whether the work took under 5 seconds, since the exact time differs from one run to the next.
A program of your own prints `elapsed` itself.

## Tips

`TIMER` with no argument counts in steps of 1/18.2 of a second, about 55 thousandths, as the PC's clock did. Use
`TIMER(0.001)` to time anything shorter than a few seconds.
<!-- src: read: libqb\internal\c\libqb\src\datetime.cpp:46-70 -->
