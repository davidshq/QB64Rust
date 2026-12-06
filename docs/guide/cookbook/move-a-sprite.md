# Move a sprite without flicker

The program moves a picture of a rocket around the window with the arrow keys. Each frame is drawn whole before
it is shown, so the picture never flickers.

<!-- begin generated: recipe:move-a-sprite -->
```qb64
' Move a rocket with the arrow keys, drawn without flicker. Esc ends.
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, STEP_SIZE = 8
DIM ship AS LONG, x AS INTEGER, y AS INTEGER, k AS STRING

SCREEN _NEWIMAGE(320, 200, 32)
ship = _LOADIMAGE("ship.png", 32)
x = 144: y = 84

' From here on, the window shows only what _DISPLAY sends to it.
_DISPLAY
DO
    ' Draw the whole frame: the background, then the rocket on top.
    CLS , _RGB32(0, 0, 40)
    _PUTIMAGE (x, y), ship
    _PRINTSTRING (4, 4), "Arrow keys move. Esc ends."
    _DISPLAY

    k = INKEY$
    IF LEN(k) = 2 THEN
        SELECT CASE ASC(k, 2)
            CASE KEY_UP: y = _MAX(y - STEP_SIZE, 0)
            CASE KEY_DOWN: y = _MIN(y + STEP_SIZE, 200 - 32)
            CASE KEY_LEFT: x = _MAX(x - STEP_SIZE, 0)
            CASE KEY_RIGHT: x = _MIN(x + STEP_SIZE, 320 - 32)
        END SELECT
    END IF
    _LIMIT 60
LOOP UNTIL k = CHR$(27)
_FREEIMAGE ship
SYSTEM
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after it presses `right`, `right`, `right`, `up`, `up`, `esc`.
<!-- end generated -->

The test puts `ship.png`, a picture of 32 by 32 pixels, beside the program.

## How it works

The rocket is loaded once, before the loop, as in [Show a picture](show-an-image.md).

Each time round the loop, the program draws a whole frame: [`CLS`](../../reference/entries/cls.md)` , color`
fills the screen with the background color, and [`_PUTIMAGE`](../../reference/entries/_putimage.md) puts the
rocket at `(x, y)`. Drawn straight onto the window, the empty background would show for a moment before the rocket
is drawn again, and the rocket would flicker.

[`_DISPLAY`](../../reference/entries/_display.md) prevents that. The first `_DISPLAY`, before the loop, turns off
the automatic updating of the window. From then on the window changes only at each `_DISPLAY`, which shows the
finished frame all at once.

The arrow keys are read with [`INKEY$`](../../reference/entries/inkey-str.md), as in
[Read the arrow keys](arrow-keys.md). [`_MAX`](../../reference/entries/_min.md) and `_MIN` keep the rocket inside
the window. [`_LIMIT`](../../reference/entries/_limit.md) `60` makes the loop run at most 60 times a second, so the
rocket moves at the same speed on a fast computer and a slow one.

## Tips

`INKEY$` gives the keys one at a time, at the speed the keyboard repeats them. For smooth movement while a key is
held, read [`_KEYDOWN`](../../reference/entries/_keydown.md) each frame instead.
<!-- src: language/keyboard "_KEYDOWN" -->
