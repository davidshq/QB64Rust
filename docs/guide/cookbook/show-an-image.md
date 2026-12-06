# Show a picture

The program loads a picture of a rocket from a PNG file and shows it twice: at its own size, and four times
larger.

<!-- begin generated: recipe:show-an-image -->
```qb64
' Load a picture from a file and show it, at its own size and four times larger.
DIM ship AS LONG
SCREEN _NEWIMAGE(320, 200, 32)

ship = _LOADIMAGE("ship.png", 32)
IF ship = -1 THEN
    PRINT "ship.png could not be loaded."
ELSE
    _PUTIMAGE (40, 60), ship ' at its own size, 32 by 32
    _PUTIMAGE (120, 20)-(247, 147), ship ' stretched to 128 by 128
    _FREEIMAGE ship
    _PRINTSTRING (10, 180), "Press a key to end."
END IF
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after it presses `space`.
<!-- end generated -->

The test puts `ship.png`, a picture of 32 by 32 pixels, beside the program.

## How it works

[`_LOADIMAGE`](../../reference/entries/_loadimage.md)`("ship.png", 32)` reads the file into a new 32-bit image
and gives its handle, a number that names the image. It gives -1 when the file cannot be loaded, so the program
checks that first.

[`_PUTIMAGE`](../../reference/entries/_putimage.md) copies the image onto the screen. With one point, it puts the
image's top left corner there, at the image's own size. With two points, it stretches the image to fill the box
between them: here 128 by 128 pixels. The transparent parts of the PNG let the background show through.

[`_FREEIMAGE`](../../reference/entries/_freeimage.md) frees the image once it is no longer needed. What was copied
onto the screen stays.

## Tips

An image lasts until `_FREEIMAGE` frees it, even after the SUB that loaded it ends. A program that loads an image
in a loop, and never frees it, uses more memory each time round.
<!-- src: language/images "Image handles"; tests\reference\examples\_freeimage_1 -->
