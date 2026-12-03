# Count down

The program counts down from 3 to 1, one number a second, then prints "Go!".

<!-- begin generated: recipe:countdown -->
```qb64
DIM i AS INTEGER

PRINT "Get ready..."
FOR i = 3 TO 1 STEP -1
    PRINT i
    _DELAY 1 ' wait one second
NEXT
PRINT "Go!"
SYSTEM
```

Output:

```text
Get ready...
 3 
 2 
 1 
Go!
```
<!-- end generated -->

## How it works

The [`FOR`](../../reference/entries/for.md) loop counts from 3 down to 1: `STEP -1` makes it go down.
[`_DELAY`](../../reference/entries/_delay.md) `1` waits one second after each number. The wait may be a fraction,
as `_DELAY 0.25`.

## Tips

`_DELAY` always waits the whole time. [`SLEEP`](../../reference/entries/sleep.md) `1` also waits a second, but a
key pressed meanwhile ends it early, which suits "press a key to skip".
<!-- src: language/screen-output "Pacing statements"; tests\corpus\screen\d15_pacing; tests\upstream\compile_tests\timer\sleep_ends_early -->

