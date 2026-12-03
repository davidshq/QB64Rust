# Read the arrow keys

The program moves an `@` around the window with the arrow keys, and ends when Esc is pressed.

<!-- begin generated: recipe:arrow-keys -->
```qb64
' Move an @ around the screen with the arrow keys. Esc ends.
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
DIM x AS INTEGER, y AS INTEGER, k AS STRING

x = 40: y = 12
DO
    CLS
    PRINT "Arrow keys move the @. Esc ends."
    LOCATE y, x: PRINT "@";

    ' Wait for a key, without keeping the processor busy.
    DO
        k = INKEY$
        _LIMIT 60
    LOOP WHILE k = ""

    ' An arrow key gives two characters: CHR$(0), then its code.
    IF LEN(k) = 2 THEN
        SELECT CASE ASC(k, 2)
            CASE KEY_UP: IF y > 2 THEN y = y - 1
            CASE KEY_DOWN: IF y < 24 THEN y = y + 1
            CASE KEY_LEFT: IF x > 1 THEN x = x - 1
            CASE KEY_RIGHT: IF x < 80 THEN x = x + 1
        END SELECT
    END IF
LOOP UNTIL k = CHR$(KEY_ESC)
SYSTEM
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after it presses `right`, `right`, `right`, `up`, `up`, `left`, `esc`.
<!-- end generated -->

## How it works

Each time round the main loop, the program clears the window with [`CLS`](../../reference/entries/cls.md), prints
the instructions, and puts the `@` at row `y`, column `x` with [`LOCATE`](../../reference/entries/locate.md).

The inner loop waits for a key. [`INKEY$`](../../reference/entries/inkey-str.md) gives the next key pressed, or an
empty string when there is none, so the loop asks again until it gets one.
[`_LIMIT`](../../reference/entries/_limit.md) `60` makes the loop run at most 60 times a second, so waiting does
not keep the processor busy.

A letter or Esc gives one character. An arrow key gives two: `CHR$(0)`, then a code, 72 for up, 80 for down, 75
for left and 77 for right. The [`SELECT CASE`](../../reference/entries/select-case.md) reads the code with
[`ASC`](../../reference/entries/asc.md)`(k, 2)` and moves the `@`, keeping it inside the window. The codes are
named by a [`CONST`](../../reference/entries/const.md), so the program says what it means. The
[Key codes](../../reference/appendix-keys.md) appendix lists the codes of every key.

## Tips

To tell whether a key is held down, rather than read the keys pressed one by one, use
[`_KEYDOWN`](../../reference/entries/_keydown.md). A game that moves while a key is held uses it.
<!-- src: language/keyboard "_KEYDOWN" -->
