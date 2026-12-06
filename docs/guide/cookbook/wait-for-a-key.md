# Wait for a key

The program waits for a key, says which key it was, and then waits for Esc to end.

<!-- begin generated: recipe:wait-for-a-key -->
```qb64
' Wait for a key, then say which one it was. Esc ends.
DIM k AS STRING

PRINT "Press any key."
DO
    k = INKEY$
    _LIMIT 30
LOOP WHILE k = ""

IF LEN(k) = 1 THEN
    PRINT "You pressed "; k; ", character code"; ASC(k)
ELSE
    PRINT "You pressed a special key, code"; ASC(k, 2)
END IF

PRINT "Press Esc to end."
DO
    _LIMIT 30
LOOP UNTIL INKEY$ = CHR$(27)
SYSTEM
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after it presses `Q`, `esc`.
<!-- end generated -->

## How it works

[`INKEY$`](../../reference/entries/inkey-str.md) never waits. It gives the next key pressed, or an empty string
when there is none. So the program asks again and again in a loop until it gets a key.
[`_LIMIT`](../../reference/entries/_limit.md) `30` lets the loop run at most 30 times a second, which leaves the
processor free while nothing happens.

A letter, a digit or Esc gives a string of one character, and [`ASC`](../../reference/entries/asc.md) gives its
code: 81 for `Q`. A key such as an arrow or F1 gives two characters, `CHR$(0)` and a code, as
[Read the arrow keys](arrow-keys.md) shows.

The second loop reads `INKEY$` in its condition and ends when the key is Esc, `CHR$(27)`. Any other key is read
and dropped.
