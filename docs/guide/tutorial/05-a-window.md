# 5. A window

In this chapter the program opens a window of its own and draws the three things the game is made of: a wall, a
gem and the player.

## A window of pixels

Until now the programs wrote lines of text. A game draws. This line makes the window a picture 480
[pixels](../../reference/glossary.md) wide and 384 high:

```qb64
SCREEN _NEWIMAGE(480, 384, 32)
```

[`_NEWIMAGE`](../../reference/entries/_newimage.md) makes the picture: its width, its height, and `32`, which asks
for millions of colors. [`SCREEN`](../../reference/entries/screen.md) makes that picture the window.
[`_TITLE`](../../reference/entries/_title.md) puts a name in the window's title bar.

A pixel is found by two numbers: x, how far across from the left edge, and y, how far down from the top. Both
start at 0. So the top-left pixel is (0, 0), and the bottom-right one of this window is (479, 383). Note that y
counts down, not up as in a graph at school.

## A first square

<!-- begin generated: tutorial:c05-window -->
```qb64
OPTION _EXPLICIT
SCREEN _NEWIMAGE(480, 384, 32)
_TITLE "Gem Hunt"
LINE (32, 32)-(63, 63), _RGB32(110, 110, 120), BF
_PRINTSTRING (32, 96), "A wall, 32 pixels square."
END
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after the steps of its script, `c05-window.keys`.
<!-- end generated -->

[`LINE`](../../reference/entries/line.md) draws from one corner, `(32, 32)`, to the opposite one, `(63, 63)`.
`BF` at the end makes it a filled box, 32 pixels on each side. Without `BF`, `LINE` draws a straight line between
the two points.

[`_RGB32`](../../reference/entries/_rgb32.md) makes a color from three amounts, each from 0 to 255: red, green
and blue. `_RGB32(110, 110, 120)` is a gray with a little blue. `_RGB32(255, 0, 0)` is pure red, and
`_RGB32(0, 0, 0)` black.

[`_PRINTSTRING`](../../reference/entries/_printstring.md) writes text with its top-left corner at a pixel.

`END` works as before: "Press any key to continue" appears at the bottom of the window.

## Names for numbers that never change

The maze is made of squares, called tiles, each 32 pixels across. That number appears all over a game's program.
A [`CONST`](../../reference/entries/const.md) gives it a name:

```qb64
CONST TILE = 32
```

Now the program can say `TILE` wherever it means the size of a tile. If you want bigger tiles later, you change
one line. A [constant](../../reference/glossary.md) cannot be changed while the program runs. Its name is often
written in capitals, so that you can tell it from a variable. A constant can hold a color too:

```qb64
CONST WALL_COLOR = _RGB32(110, 110, 120)
```

## Circles

[`CIRCLE`](../../reference/entries/circle.md) draws a circle round a center, with a radius in pixels.
[`PAINT`](../../reference/entries/paint.md) fills the shape around a pixel with a color, as a paint pot does in a
drawing program. Together they make a filled circle:

```qb64
CIRCLE (5 * TILE + TILE / 2, 1 * TILE + TILE / 2), 12, PLAYER_COLOR
PAINT (5 * TILE + TILE / 2, 1 * TILE + TILE / 2), PLAYER_COLOR
```

The center is worked out from the tile: the tile in column 5 starts at x = `5 * TILE`, and its middle is half a
tile further, `TILE / 2`.

## The whole program

<!-- begin generated: tutorial:c05-tiles -->
```qb64
' Gem Hunt, chapter 5: the three things the game draws.
OPTION _EXPLICIT
CONST TILE = 32
CONST WALL_COLOR = _RGB32(110, 110, 120)
CONST GEM_COLOR = _RGB32(0, 220, 120)
CONST PLAYER_COLOR = _RGB32(255, 210, 0)

SCREEN _NEWIMAGE(15 * TILE, 12 * TILE, 32)
_TITLE "Gem Hunt"

' A wall: a filled square.
LINE (1 * TILE, 1 * TILE)-(2 * TILE - 1, 2 * TILE - 1), WALL_COLOR, BF

' A gem: a small circle, filled in.
CIRCLE (3 * TILE + TILE / 2, 1 * TILE + TILE / 2), 8, GEM_COLOR
PAINT (3 * TILE + TILE / 2, 1 * TILE + TILE / 2), GEM_COLOR

' The player: a larger circle, filled in.
CIRCLE (5 * TILE + TILE / 2, 1 * TILE + TILE / 2), 12, PLAYER_COLOR
PAINT (5 * TILE + TILE / 2, 1 * TILE + TILE / 2), PLAYER_COLOR

_PRINTSTRING (1 * TILE, 3 * TILE), "A wall, a gem and the player."
END
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after the steps of its script, `c05-tiles.keys`.
<!-- end generated -->

## Try it yourself

- Draw a whole row of wall tiles across the top of the window, with a `FOR` loop.
- Give the gem another color, and make it bigger.
- Draw a door: a brown filled box, in the tile to the right of the player.

## New words

- [`SCREEN`](../../reference/entries/screen.md) and [`_NEWIMAGE`](../../reference/entries/_newimage.md) make the
  window a picture of a size you choose.
- [`_TITLE`](../../reference/entries/_title.md) names the window.
- [`LINE`](../../reference/entries/line.md) draws a line, a box, or with `BF` a filled box.
- [`_RGB32`](../../reference/entries/_rgb32.md) makes a color from red, green and blue.
- [`_PRINTSTRING`](../../reference/entries/_printstring.md) writes text at a pixel.
- [`CONST`](../../reference/entries/const.md) names a value that never changes.
- [`CIRCLE`](../../reference/entries/circle.md) draws a circle, and [`PAINT`](../../reference/entries/paint.md)
  fills a shape.

Back: [4. Loops](04-loops.md). Next: [6. Keys](06-keys.md)
