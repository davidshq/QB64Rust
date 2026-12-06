# Make a window of a chosen size

The program opens a window of 640 by 360 pixels with its own title, and says how much text fits in it.

<!-- begin generated: recipe:window-of-a-size -->
```qb64
' A window of 640 by 360 pixels with a title of its own.
SCREEN _NEWIMAGE(640, 360, 32)
_TITLE "My Game"

PRINT "This window is"; _WIDTH; "pixels wide and"; _HEIGHT; "high."
PRINT "Text fits in"; _WIDTH \ _FONTWIDTH; "columns and"; _HEIGHT \ _FONTHEIGHT; "rows."
PRINT
PRINT "Press a key to end."
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after it presses `space`.
<!-- end generated -->

## How it works

[`_NEWIMAGE`](../../reference/entries/_newimage.md)`(640, 360, 32)` makes a picture 640 pixels wide and 360
high, with 32-bit colors. [`SCREEN`](../../reference/entries/screen.md) shows it as the window, which takes its
size. [`_TITLE`](../../reference/entries/_title.md) sets the text in the window's title bar.

[`_WIDTH`](../../reference/entries/_width.md) and `_HEIGHT` give the size of the screen in pixels.
[`_FONTWIDTH`](../../reference/entries/_fontwidth.md) and `_FONTHEIGHT` give the size of one character, so
dividing with `\` gives how many columns and rows of text fit: 80 by 22 here, with the 8 by 16 font a window starts
with.

## Tips

A program without a `SCREEN` statement runs in a text window of 80 columns and 25 rows, `SCREEN 0`. Use
`_NEWIMAGE` for a window of any size in pixels.
<!-- src: language/screen-output "SCREEN"; language/screen-output "Text output in a window"; tests\reference\examples\_newimage_1 -->
