# Print text in color

The program prints a line in each of the 16 text colors, then three words on colored backgrounds.

<!-- begin generated: recipe:text-in-color -->
```qb64
' Text in the 16 colors of a text screen, and on colored backgrounds.
DIM c AS INTEGER

FOR c = 0 TO 15
    COLOR c, 0
    IF c = 0 THEN COLOR 0, 7 ' black text needs a light background to be seen
    PRINT USING "Color ##: "; c;
    PRINT "The quick brown fox"
NEXT

COLOR 15, 1: PRINT " White on blue ";
COLOR 0, 2: PRINT " Black on green ";
COLOR 14, 4: PRINT " Yellow on red "
COLOR 7, 0
PRINT
PRINT "Press a key to end."
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after it presses `space`.
<!-- end generated -->

## How it works

[`COLOR`](../../reference/entries/color.md)` foreground, background` sets the colors of the text printed after
it. On a text screen the foreground is 0 to 15, or 16 to 31 to blink, and the background 0 to 7: 0 black, 1 blue,
2 green, 4 red, 7 light gray, 14 yellow, 15 white, and the others between. Black text on a black background cannot be seen, so color 0 is
printed on light gray.

[`PRINT USING`](../../reference/entries/print-using.md) `"Color ##: "` prints the number in two places, so the
lines stay lined up. The `;` at the end of a `PRINT` keeps the next `PRINT` on the same line.

`COLOR 7, 0` at the end goes back to the usual light gray on black.

## Tips

In a window made by `_NEWIMAGE` with 32-bit colors, `COLOR` takes 32-bit colors made with
[`_RGB32`](../../reference/entries/_rgb32.md) instead of the numbers 0 to 15.
<!-- src: language/screen-output "Text-screen statements"; verification\v82_q1_color_ranges -->
