# Draw shapes

The program opens a window of 320 by 200 pixels and draws boxes, a line, a filled circle and a row of dots in it.

<!-- begin generated: recipe:draw-shapes -->
```qb64
' Draw lines, boxes and circles in a window of 320 by 200 pixels.
SCREEN _NEWIMAGE(320, 200, 32)

LINE (0, 0)-(319, 199), _RGB32(0, 0, 64), BF ' a filled box: the dark blue background
LINE (20, 20)-(140, 90), _RGB32(255, 255, 0), B ' a yellow box outline
LINE (30, 30)-(130, 80), _RGB32(200, 0, 0), BF ' a red filled box inside it
LINE (20, 110)-(300, 110), _RGB32(255, 255, 255) ' a white line

CIRCLE (230, 55), 35, _RGB32(0, 255, 0) ' a green circle
PAINT (230, 55), _RGB32(0, 128, 0), _RGB32(0, 255, 0) ' filled up to its green edge

DIM i AS INTEGER
FOR i = 0 TO 9
    PSET (20 + i * 30, 140), _RGB32(255, 255, 255) ' a row of dots
NEXT

_PRINTSTRING (20, 170), "Press a key to end."
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after it presses `space`.
<!-- end generated -->

## How it works

[`SCREEN`](../../reference/entries/screen.md) `_NEWIMAGE(320, 200, 32)` makes the window: 320 pixels wide, 200
high, with 32-bit colors. [`_RGB32`](../../reference/entries/_rgb32.md) makes a color from its red, green and
blue parts, each 0 to 255. The pixel at the top left is (0, 0), and y grows downwards.

[`LINE`](../../reference/entries/line.md) draws a line from one corner to the other. With `B` at the end it draws
the outline of a box with those corners, and with `BF` a filled box.
[`CIRCLE`](../../reference/entries/circle.md) draws a circle by its center and radius.
[`PAINT`](../../reference/entries/paint.md) fills the area around a point with a color, up to a border of another
color: here the circle's green edge. [`PSET`](../../reference/entries/pset.md) sets one pixel, in a
[`FOR`](../../reference/entries/for.md) loop whose counter `i` is declared with
[`DIM`](../../reference/entries/dim.md) first.
[`_PRINTSTRING`](../../reference/entries/_printstring.md) writes text at a place given in pixels.

The last loop waits for a key, as in [Read the arrow keys](arrow-keys.md), so that the window stays open.

## Tips

`PAINT` stops only at its border color. When a shape's edge has a gap, or is drawn in another color, the fill
leaks out through it and can cover the whole window.
<!-- src: language/screen-output "Drawing statements"; tests\reference\examples\paint_1 -->
