# Switch to full screen

The program opens a window, and the F key switches it between the window and full screen.

<!-- begin generated: recipe:full-screen -->
```qb64
' Switch between a window and full screen with the F key. Esc ends.
DIM k AS STRING
SCREEN _NEWIMAGE(640, 480, 32)
PRINT "Press F to switch full screen on or off, Esc to end."
DO
    k = INKEY$
    IF UCASE$(k) = "F" THEN
        IF _FULLSCREEN THEN _FULLSCREEN _OFF ELSE _FULLSCREEN
    END IF
    _LIMIT 30
LOOP UNTIL k = CHR$(27)
SYSTEM
```

Not run: It takes over the whole display, which a test on a hidden desktop cannot show or compare.
<!-- end generated -->

## How it works

[`_FULLSCREEN`](../../reference/entries/_fullscreen.md) as a statement makes the program fill the whole display,
stretching its screen to fit. `_FULLSCREEN _OFF` goes back to a window. Used as a function, `_FULLSCREEN` gives 0
while the program is in a window, so the `IF` switches to whichever mode the program is not in.

The loop reads keys with [`INKEY$`](../../reference/entries/inkey-str.md), as in
[Read the arrow keys](arrow-keys.md). [`UCASE$`](../../reference/entries/ucase-str.md) makes `f` and `F` the same.
