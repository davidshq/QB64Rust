# Pictures and sprites

This guide draws a game with pictures instead of boxes and circles. You will draw tiles from one picture file,
put pictures with transparent parts over a background, keep the background on an image of its own, and then
give Gem Hunt, the tutorial's maze game, its tiles from a picture file. You should know how to open a window
and draw in it ([chapter 5 of the tutorial](../tutorial/05-a-window.md)) and how to write a `SUB` and a
`FUNCTION` ([chapter 8](../tutorial/08-your-own-words.md)). The recipe
[Show a picture](../cookbook/show-an-image.md) loads one picture and puts it on the screen; this guide starts
from there.

The programs are written for the edition `next`, as a new project is: each variable is declared, and a `SUB` is
called with its arguments in parentheses, `DrawTile(sheet, 2, 8, 96)` ([Editions](../../reference/chapters/editions.md)).

## Tiles from one picture

A game needs many small pictures: walls, floors, gems, the player. Keeping them side by side in one file, a
sheet of tiles, means one file to load and one handle to keep. `tiles.png` holds six tiles of 32 by 32 pixels,
192 pixels across in all, so tile n starts at x = n * 32.

`_PUTIMAGE` takes a rectangle of the sheet as its last part, and a point on the screen as its first. With only a
point, the rectangle is copied at its own size, its top left corner at the point
([`_PUTIMAGE`](../../reference/entries/_putimage.md)):

```qb64
SUB DrawTile (sheet AS LONG, n AS LONG, x AS LONG, y AS LONG)
    _PUTIMAGE (x, y), sheet, , (n * TILE, 0)-(n * TILE + TILE - 1, TILE - 1)
END SUB
```

The empty place between the two commas is the destination. Left out, it is the screen, or the image that
`_DEST` names.

<!-- begin generated: topic:sprites-sheet -->
```qb64
' Draws tiles from one picture file that holds several of them side by side: a sheet of tiles.
CONST TILE = 32
DIM sheet AS LONG
DIM n AS LONG

SCREEN _NEWIMAGE(320, 160, 32)
sheet = _LOADIMAGE("tiles.png", 32)
IF sheet >= -1 THEN
    PRINT "Cannot load tiles.png"
    END
END IF

_PRINTSTRING (8, 8), "The sheet, as it is in the file:"
_PUTIMAGE (8, 28), sheet
_PRINTSTRING (8, 76), "Tile 2 (the gem), three times:"
FOR n = 0 TO 2
    DrawTile(sheet, 2, 8 + n * 40, 96)
NEXT
DrawTile(sheet, 5, 128, 96)
_FREEIMAGE sheet
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM

' Draws tile number n of the sheet with its top left corner at (x, y). Tile n starts at x = n * TILE in the sheet.
SUB DrawTile (sheet AS LONG, n AS LONG, x AS LONG, y AS LONG)
    _PUTIMAGE (x, y), sheet, , (n * TILE, 0)-(n * TILE + TILE - 1, TILE - 1)
END SUB
```

The program runs in a window. The test compares the screen it leaves with its reviewed recording, after it presses `space`.
<!-- end generated -->

The window shows the whole sheet, then the gem three times and the player once, each the size it is in the
file:

![The sheet of six tiles, then three green gems and the yellow face, each 32 by 32 pixels](sprites-sheet.png)

**Tip.** Check what `_LOADIMAGE` gives before you draw with it, as the program does. A file it cannot load,
because the name is wrong or the file is not in the program's folder, gives -1 and no error. Drawing from -1
then stops the program with "Invalid handle", which does not say which file was missing. A picture that loaded
has a handle below -1.
<!-- src: tests\reference\examples\_loadimage_1; tests\reference\examples\_loadimage_2 -->

## Transparent pixels

A sprite is rarely a full square: a ball is round, and the corners around it must show what is behind. A pixel
of a 32-bit image has an alpha besides its red, green and blue: 255 is opaque, 0 is fully transparent, and
values between let the background show through.

<!-- begin generated: topic:sprites-transparent -->
```qb64
' Draws pictures with transparent parts over stripes: a PNG that keeps the alpha of each pixel, and a BMP whose
' background color is made transparent with _CLEARCOLOR.
DIM ball AS LONG
DIM ship AS LONG
DIM magenta AS _UNSIGNED LONG
DIM n AS LONG
SCREEN _NEWIMAGE(400, 130, 32)
ball = _LOADIMAGE("ball.png", 32)
ship = _LOADIMAGE("ship.bmp", 32)
IF ball >= -1 OR ship >= -1 THEN
    PRINT "Cannot load ball.png or ship.bmp"
    END
END IF
FOR n = 0 TO 3
    Stripes(n * 100 + 10, 20)
NEXT
' A PNG keeps the alpha of each pixel: the ring around the ball is half transparent.
_PUTIMAGE (34, 28), ball
Label(0, "ball.png", "")
' A BMP has no alpha, so its magenta background is drawn too.
_PUTIMAGE (134, 28), ship
Label(1, "ship.bmp", "")
' _CLEARCOLOR makes each magenta pixel of the image transparent.
magenta = _RGB32(255, 0, 255)
_CLEARCOLOR magenta, ship
_PUTIMAGE (234, 28), ship
Label(2, "ship.bmp", "clear color")
' With blending off, _PUTIMAGE copies the pixels as they are, transparent ones too.
_DONTBLEND
_PUTIMAGE (334, 28), ball
_BLEND
Label(3, "ball.png", "_DONTBLEND")
_FREEIMAGE ball
_FREEIMAGE ship
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM

' Draws ten stripes, 8 pixels wide and 48 high, with their top left corner at (x, y).
SUB Stripes (x AS LONG, y AS LONG)
    DIM i AS LONG
    FOR i = 0 TO 9
        IF i MOD 2 = 0 THEN
            LINE (x + i * 8, y)-(x + i * 8 + 7, y + 47), _RGB32(240, 200, 60), BF
        ELSE
            LINE (x + i * 8, y)-(x + i * 8 + 7, y + 47), _RGB32(40, 110, 60), BF
        END IF
    NEXT
END SUB

' Writes two lines of text under panel n.
SUB Label (n AS LONG, top AS STRING, bottom AS STRING)
    _PRINTSTRING (n * 100 + 10, 76), top
    _PRINTSTRING (n * 100 + 10, 92), bottom
END SUB
```

The program runs in a window. The test compares the screen it leaves with its reviewed recording, after it presses `space`.
<!-- end generated -->

The window has four panels over the same stripes:

![Four panels over yellow and green stripes: a red ball with a pale ring, a ship on a magenta square, the ship without the square, and the ball in a black square](sprites-transparent.png)

1. `ball.png` keeps the alpha of each pixel. The corners are transparent, and the white ring around the ball has
   an alpha of 128, so the stripes show through it, paler.
2. `ship.bmp` has no alpha: a BMP file stores red, green and blue only. Its magenta background is drawn as a
   square.
3. `_CLEARCOLOR magenta, ship` makes each magenta pixel of the ship transparent, so the stripes show around the
   arrow. On a 32-bit image this changes the pixels once, setting their alpha to 0
   ([`_CLEARCOLOR`](../../reference/entries/_clearcolor.md)).
4. With `_DONTBLEND`, `_PUTIMAGE` copies the ball's pixels as they are, alpha and all, instead of mixing them
   with the stripes. The transparent corners come out as a black square, and the ring as plain white.

`_PUTIMAGE` blends only when both images blend, the picture and the image it is drawn on. Turning blending off
on either one copies the pixels ([`_BLEND`](../../reference/entries/_blend.md)). A new 32-bit image blends.

**Tip.** Keep a 32-bit color in an `_UNSIGNED LONG`, as the program keeps `magenta`. In a `LONG`, an opaque
color becomes a negative number, and it is not equal to what `POINT` reads from a pixel of that color.
<!-- src: tests\reference\examples\_rgb32_2; tests\guide\topics\sprites-transparent -->

## A background of its own

A game draws each frame whole: the background, then the sprites over it. Drawing the background again for each
frame, line by line, is slow when it is made of many parts. Draw it once on an image of its own instead, and
copy that image to the screen at the start of each frame.

`MakeBackground` makes the image with `_NEWIMAGE`, makes it the destination with `_DEST` so that `LINE`,
`CIRCLE` and `PAINT` draw on it, and gives the screen back as the destination before it returns:

```qb64
    img = _NEWIMAGE(w, h, 32)
    old = _DEST
    _DEST img
```

<!-- begin generated: topic:sprites-layers -->
```qb64
' Draws a background once on an image of its own, then copies it to the screen each frame under the moving sprites.
CONST FRAMES = 90
DIM back AS LONG
DIM ball AS LONG
DIM frame AS LONG
SCREEN _NEWIMAGE(320, 200, 32)
back = MakeBackground(320, 200)
' The background has no transparent pixel, so it is copied without blending, which is faster.
_DONTBLEND back
ball = MakeBall(16)
FOR frame = 1 TO FRAMES
    _LIMIT 60
    _PUTIMAGE (0, 0), back
    _PUTIMAGE (frame * 3, 60), ball
    _PUTIMAGE (frame * 2, 100), ball
    _PUTIMAGE (300 - frame * 3, 140), ball
    _DISPLAY
NEXT
_PRINTSTRING (8, 8), "Done after" + STR$(FRAMES) + " frames."
_DISPLAY
_FREEIMAGE ball
_FREEIMAGE back
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM

' Makes an image of w by h pixels with the sky, the sun and the ground on it, and gives its handle. The image
' still exists after the FUNCTION returns: only _FREEIMAGE frees it.
FUNCTION MakeBackground (w AS LONG, h AS LONG) RETURNS LONG
    DIM img AS LONG
    DIM old AS LONG
    DIM y AS LONG
    img = _NEWIMAGE(w, h, 32)
    old = _DEST
    _DEST img
    FOR y = 0 TO h - 41
        LINE (0, y)-(w - 1, y), _RGB32(90, 140, 255 - y \ 2)
    NEXT
    CIRCLE (w - 50, 40), 20, _RGB32(255, 220, 80)
    PAINT (w - 50, 40), _RGB32(255, 220, 80)
    LINE (0, h - 40)-(w - 1, h - 1), _RGB32(60, 150, 60), BF
    _DEST old
    MakeBackground = img
END FUNCTION

' Makes a red ball of radius r on an image of its own, and gives its handle. The corners stay transparent, as in
' every new 32-bit image.
FUNCTION MakeBall (r AS LONG) RETURNS LONG
    DIM img AS LONG
    DIM old AS LONG
    img = _NEWIMAGE(r * 2, r * 2, 32)
    old = _DEST
    _DEST img
    CIRCLE (r, r), r - 1, _RGB32(220, 40, 40)
    PAINT (r, r), _RGB32(220, 40, 40)
    _DEST old
    MakeBall = img
END FUNCTION
```

The program runs in a window. The test compares the screen it leaves with its reviewed recording, after it presses `space`.
<!-- end generated -->

Each of the 90 frames copies the background over the whole screen, which erases the balls of the frame before,
then draws the three balls a little further on. The window shows the last frame:

![A blue sky with a yellow sun, green ground, and three red balls](sprites-layers.png)

`_DISPLAY` shows each frame only when it is whole, as in the recipe
[Move a sprite without flicker](../cookbook/move-a-sprite.md).

**Tip.** An image stays until `_FREEIMAGE` frees it. The images that `MakeBackground` and `MakeBall` make still
exist after the `FUNCTION` returns, which is why the program can draw from their handles. So free each image
when the program no longer needs it, or a program that makes images in a loop keeps taking memory.
<!-- src: tests\guide\topics\sprites-layers; tests\reference\examples\_freeimage_1 -->

**Tip.** Copy a picture that has no transparent pixel, such as a background, with blending off. The program
does it with `_DONTBLEND back`, once. Putting a 32 by 32 picture 200,000 times took 11 to 38 times as long with
blending on, in three runs on one machine. Leave blending on for a sprite with transparent pixels, or its
corners are copied too, as panel 4 above shows.
<!-- src: tests\guide\README.md; tools\guide\blend_timing; tests\reference\examples\_blend_2 -->

## Hardware images

The images of this guide are software images: the program's own pixels, which `LINE`, `PSET` and `POINT` work
on. QB64 also has hardware images, kept for the graphics card to draw on the window. `_COPYIMAGE(img, 33)` makes
one from a 32-bit image, and `_LOADIMAGE(name, 33)` loads one
([`_COPYIMAGE`](../../reference/entries/_copyimage.md), [`_LOADIMAGE`](../../reference/entries/_loadimage.md)).
`_PUTIMAGE` draws a hardware image on the window, in a layer of its own above the screen's pixels by default
([`_DISPLAYORDER`](../../reference/entries/_displayorder.md)). The programs here keep to software images.

## In Gem Hunt

The tutorial's [finished game](../tutorial/10-levels-and-a-best-score.md) draws its tiles with `LINE` and
`CIRCLE`. This version draws them from `tiles.png`, the sheet of the first section, and plays the same three
mazes.

The tiles of the sheet get names with an `ENUM`, a list of names for numbers. The first member is 0 and each
next one is one more, so each member's value is the tile's place in the sheet
([Enums](../../reference/chapters/enums.md)):

```qb64
ENUM Sprite
    Floor
    Wall
    Gem
    Door
    Open
    Player
END ENUM
```

The program loads the sheet once, after it opens the window, and checks the handle:

```qb64
sheet = _LOADIMAGE("tiles.png", 32)
IF sheet >= -1 THEN
    PRINT "Cannot load tiles.png"
    END
END IF
```

`DrawTile` now picks a sprite for each kind of tile, and the floor is a tile too. `DrawSprite` finds the sprite
in the sheet with `CLNG(s) * TILE`. `CLNG` gives the number of a member of the `ENUM`:

```qb64
SUB DrawTile (r AS INTEGER, c AS INTEGER)
    SELECT CASE tile(r, c)
        CASE "#"
            DrawSprite(Sprite.Wall, r, c)
        CASE "*"
            DrawSprite(Sprite.Gem, r, c)
        CASE "D"
            IF gemsLeft = 0 THEN DrawSprite(Sprite.Open, r, c) ELSE DrawSprite(Sprite.Door, r, c)
        CASE ELSE
            DrawSprite(Sprite.Floor, r, c)
    END SELECT
END SUB

' Draws sprite s of the sheet on the tile at row r, column c. Sprite s starts at x = s * TILE in the sheet.
SUB DrawSprite (s AS Sprite, r AS INTEGER, c AS INTEGER)
    DIM x AS LONG
    DIM y AS LONG
    DIM sx AS LONG
    x = (c - 1) * TILE
    y = (r - 1) * TILE
    sx = CLNG(s) * TILE
    _PUTIMAGE (x, y), sheet, , (sx, 0)-(sx + TILE - 1, TILE - 1)
END SUB
```

`DrawMaze` draws the player last, with `DrawSprite(Sprite.Player, player.row, player.col)`. The player's tile is
transparent around the face, so the floor or the open door shows behind it.

The four ways to walk are an `ENUM` too, so `MovePlayer` takes one value, `Direction.Up`, in place of two numbers
for a step:

```qb64
SUB MovePlayer (way AS Direction)
    DIM r AS INTEGER
    DIM c AS INTEGER
    r = player.row
    c = player.col
    SELECT CASE way
        CASE Direction.Up
            r = r - 1
        CASE Direction.Down
            r = r + 1
        CASE Direction.Left
            c = c - 1
        CASE Direction.Right
            c = c + 1
    END SELECT
```

The whole program:

<!-- begin generated: topic:sprites-gem-hunt -->
```qb64
' Gem Hunt with pictures: the tutorial's finished game, its tiles drawn from one picture file, tiles.png.
CONST TILE = 32, COLUMNS = 15, ROWS = 11, MAZES = 3
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
CONST BEST_FILE = "gemhunt.txt"

' The tiles of tiles.png, from left to right: each member's value is its place in the sheet.
ENUM Sprite
    Floor
    Wall
    Gem
    Door
    Open
    Player
END ENUM

' The four ways the player can walk.
ENUM Direction
    Up
    Down
    Left
    Right
END ENUM

TYPE PlayerState
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
END TYPE

DIM SHARED tile(1 TO ROWS, 1 TO COLUMNS) AS STRING
DIM SHARED player AS PlayerState
DIM SHARED gemsLeft AS INTEGER
DIM SHARED best(1 TO MAZES) AS INTEGER
DIM SHARED sheet AS LONG
DIM maze AS INTEGER
DIM gaveUp AS INTEGER
DIM k AS STRING

SCREEN _NEWIMAGE(COLUMNS * TILE, ROWS * TILE + TILE, 32)
_TITLE "Gem Hunt"
sheet = _LOADIMAGE("tiles.png", 32)
IF sheet >= -1 THEN
    PRINT "Cannot load tiles.png"
    END
END IF
LoadBest()

DO
    ' The title screen.
    CLS
    _PRINTSTRING (40, 48), "G E M   H U N T"
    _PRINTSTRING (40, 88), "Collect every gem, then leave by the door."
    _PRINTSTRING (40, 108), "Arrow keys walk. Esc gives up."
    ShowBest(148)
    _PRINTSTRING (40, 248), "Press a key to start."
    k = WaitForKey$

    ' Play the mazes in order, until the last one is done or the player gives up.
    maze = 1
    gaveUp = 0
    DO WHILE maze <= MAZES AND gaveUp = 0
        LoadMaze(maze)
        IF PlayMaze THEN
            IF best(maze) = 0 OR player.moves < best(maze) THEN best(maze) = player.moves
            maze = maze + 1
        ELSE
            gaveUp = -1
        END IF
    LOOP
    SaveBest()

    ' The end of a game.
    CLS
    IF gaveUp THEN
        _PRINTSTRING (40, 48), "You gave up in maze " + _TOSTR$(maze) + "."
    ELSE
        _PRINTSTRING (40, 48), "You found every gem in every maze!"
    END IF
    ShowBest(88)
    _PRINTSTRING (40, 188), "Play again? (Y/N)"
    DO
        k = UCASE$(WaitForKey$)
    LOOP UNTIL k = "Y" OR k = "N"
LOOP UNTIL k = "N"
_FREEIMAGE sheet
SYSTEM

Maze1:
DATA "###############"
DATA "#P....#.......#"
DATA "#.###.#.#####.#"
DATA "#.#*..#.#...#.#"
DATA "#.#####.#.#.#.#"
DATA "#.......#.#*..#"
DATA "#####.###.#####"
DATA "#*..#.....#...#"
DATA "#.#.#####.#.#D#"
DATA "#.#...*.....#.#"
DATA "###############"
Maze2:
DATA "###############"
DATA "#P..#....*....#"
DATA "#.#.#.#####.#.#"
DATA "#.#...#...#.#.#"
DATA "#.#####.#.#.#.#"
DATA "#*......#...#*#"
DATA "#######.#####.#"
DATA "#.....#.....#.#"
DATA "#.###.#####.#.#"
DATA "#*..#.......#D#"
DATA "###############"
Maze3:
DATA "###############"
DATA "#.....*.......#"
DATA "#.#####.#####.#"
DATA "#.#...#.#...#.#"
DATA "#.#.#.#.#.#.#.#"
DATA "#P..#*..#.#*..#"
DATA "#####.###.#####"
DATA "#D....#...#...#"
DATA "#####.#.#.#.#.#"
DATA "#*......#...#*#"
DATA "###############"

' Plays one maze. Gives true when the player leaves by the door, and false when they give up with Esc.
FUNCTION PlayMaze RETURNS INTEGER
    DIM k AS STRING
    DO
        DrawMaze()
        _PRINTSTRING (8, ROWS * TILE + 8), "Gems left: " + _TOSTR$(gemsLeft) + "   Moves: " + _TOSTR$(player.moves)
        k = WaitForKey$
        IF k = CHR$(KEY_ESC) THEN EXIT FUNCTION
        IF ASC(k) = 0 THEN
            SELECT CASE ASC(k, 2)
                CASE KEY_UP
                    MovePlayer(Direction.Up)
                CASE KEY_DOWN
                    MovePlayer(Direction.Down)
                CASE KEY_LEFT
                    MovePlayer(Direction.Left)
                CASE KEY_RIGHT
                    MovePlayer(Direction.Right)
            END SELECT
        END IF
    LOOP UNTIL tile(player.row, player.col) = "D"
    DrawMaze()
    _PRINTSTRING (8, ROWS * TILE + 8), "Out in " + _TOSTR$(player.moves) + " moves! Press a key."
    k = WaitForKey$
    PlayMaze = -1
END FUNCTION

' Reads maze number n from its DATA lines, finds where the player starts, and counts the gems.
SUB LoadMaze (n AS INTEGER)
    DIM mapLine AS STRING
    DIM r AS INTEGER
    DIM c AS INTEGER
    SELECT CASE n
        CASE 1
            RESTORE Maze1
        CASE 2
            RESTORE Maze2
        CASE 3
            RESTORE Maze3
    END SELECT
    gemsLeft = 0
    player.moves = 0
    FOR r = 1 TO ROWS
        READ mapLine
        FOR c = 1 TO COLUMNS
            tile(r, c) = MID$(mapLine, c, 1)
            IF tile(r, c) = "P" THEN
                player.row = r
                player.col = c
                tile(r, c) = "."
            END IF
            IF tile(r, c) = "*" THEN gemsLeft = gemsLeft + 1
        NEXT
    NEXT
END SUB

' Reads the best counts from the file, if there is one. A count of 0 means the maze has not been finished yet.
SUB LoadBest
    DIM f AS INTEGER
    DIM n AS INTEGER
    IF _FILEEXISTS(BEST_FILE) THEN
        f = FREEFILE
        OPEN BEST_FILE FOR INPUT AS #f
        FOR n = 1 TO MAZES
            INPUT #f, best(n)
        NEXT
        CLOSE #f
    END IF
END SUB

' Writes the best counts to the file, one a line.
SUB SaveBest
    DIM f AS INTEGER
    DIM n AS INTEGER
    f = FREEFILE
    OPEN BEST_FILE FOR OUTPUT AS #f
    FOR n = 1 TO MAZES
        PRINT #f, best(n)
    NEXT
    CLOSE #f
END SUB

' Lists the best count of each maze, starting at pixel row y.
SUB ShowBest (y AS INTEGER)
    DIM n AS INTEGER
    DIM text AS STRING
    FOR n = 1 TO MAZES
        IF best(n) = 0 THEN
            text = "not finished yet"
        ELSE
            text = _TOSTR$(best(n)) + " moves"
        END IF
        _PRINTSTRING (40, y + (n - 1) * 20), "Maze " + _TOSTR$(n) + ", best: " + text
    NEXT
END SUB

' Draws every tile, then the player over the floor.
SUB DrawMaze
    DIM r AS INTEGER
    DIM c AS INTEGER
    CLS
    FOR r = 1 TO ROWS
        FOR c = 1 TO COLUMNS
            DrawTile(r, c)
        NEXT
    NEXT
    DrawSprite(Sprite.Player, player.row, player.col)
END SUB

' Draws the tile at row r, column c. The door is shut until every gem is found.
SUB DrawTile (r AS INTEGER, c AS INTEGER)
    SELECT CASE tile(r, c)
        CASE "#"
            DrawSprite(Sprite.Wall, r, c)
        CASE "*"
            DrawSprite(Sprite.Gem, r, c)
        CASE "D"
            IF gemsLeft = 0 THEN DrawSprite(Sprite.Open, r, c) ELSE DrawSprite(Sprite.Door, r, c)
        CASE ELSE
            DrawSprite(Sprite.Floor, r, c)
    END SELECT
END SUB

' Draws sprite s of the sheet on the tile at row r, column c. Sprite s starts at x = s * TILE in the sheet.
SUB DrawSprite (s AS Sprite, r AS INTEGER, c AS INTEGER)
    DIM x AS LONG
    DIM y AS LONG
    DIM sx AS LONG
    x = (c - 1) * TILE
    y = (r - 1) * TILE
    sx = CLNG(s) * TILE
    _PUTIMAGE (x, y), sheet, , (sx, 0)-(sx + TILE - 1, TILE - 1)
END SUB

' Waits for a key, and gives it.
FUNCTION WaitForKey$
    DIM k AS STRING
    DO
        k = INKEY$
        _LIMIT 30
    LOOP WHILE k = ""
    WaitForKey$ = k
END FUNCTION

' True when the player may walk onto the tile at row r, column c: not a wall, and not the door while it is shut.
FUNCTION CanWalk (r AS INTEGER, c AS INTEGER) RETURNS INTEGER
    SELECT CASE tile(r, c)
        CASE "#"
            CanWalk = 0
        CASE "D"
            CanWalk = (gemsLeft = 0)
        CASE ELSE
            CanWalk = -1
    END SELECT
END FUNCTION

' Moves the player one tile the way given, counts the move, and picks up a gem the player steps on.
SUB MovePlayer (way AS Direction)
    DIM r AS INTEGER
    DIM c AS INTEGER
    r = player.row
    c = player.col
    SELECT CASE way
        CASE Direction.Up
            r = r - 1
        CASE Direction.Down
            r = r + 1
        CASE Direction.Left
            c = c - 1
        CASE Direction.Right
            c = c + 1
    END SELECT
    IF CanWalk(r, c) THEN
        player.row = r
        player.col = c
        player.moves = player.moves + 1
        IF tile(r, c) = "*" THEN
            tile(r, c) = "."
            gemsLeft = gemsLeft - 1
        END IF
    END IF
END SUB
```

The program runs in a window. The test compares the screen it leaves with its reviewed recording, after the 83 keys of its script, `sprites-gem-hunt.keys`.
<!-- end generated -->

The test plays maze 1 to the door in 79 moves, as it does for the tutorial's game. It compares the screen after
four moves, with the four gems and the shut door; the screen after the last move, with the player in the open
door; and the screen the game ends on. The first of them:

![Maze 1 drawn with the sheet's tiles: brick walls, four green gems, a shut brown door and the yellow face, with "Gems left: 4 Moves: 4" below](sprites-gem-hunt.png)

## In the reference

- [Images](../../reference/chapters/images.md): handles, and drawing between images.
- [Enums](../../reference/chapters/enums.md) and [calls with parentheses](../../reference/chapters/procedures.md#calls-with-parentheses).
- The words: [`_LOADIMAGE`](../../reference/entries/_loadimage.md), [`_PUTIMAGE`](../../reference/entries/_putimage.md),
  [`_NEWIMAGE`](../../reference/entries/_newimage.md), [`_DEST`](../../reference/entries/_dest.md),
  [`_FREEIMAGE`](../../reference/entries/_freeimage.md), [`_CLEARCOLOR`](../../reference/entries/_clearcolor.md),
  [`_BLEND`](../../reference/entries/_blend.md), [`_RGB32`](../../reference/entries/_rgb32.md),
  [`_DISPLAY`](../../reference/entries/_display.md).
