# Keyboard, mouse and controllers

This guide reads the player's input in the ways a game needs. You will see what the three key words of QB64 each
give for the same keys, move something while a key is held, read clicks on tiles, read a game controller, and
then put all three behind one `FUNCTION` that answers "which way?". You should know the game loop and the arrow
keys of [chapter 6 of the tutorial](../tutorial/06-keys.md), and how to write a `FUNCTION`
([chapter 8](../tutorial/08-your-own-words.md)).

The programs are written for the edition `next`, as a new project is: each variable is declared, and a `SUB` is
called with its arguments in parentheses ([Editions](../../reference/chapters/editions.md)).

Which word to use:

| To | Use | Why |
|---|---|---|
| Type a name or a line of text | `LINE INPUT` | It shows what is typed and lets the player correct it ([Read a line of text](../cookbook/read-a-line.md)) |
| Choose from a menu | `INKEY$` | One character for each key pressed, in order |
| Move one step for each press | `INKEY$` or `_KEYHIT` | Each press comes once, however short |
| Move while a key is held | `_KEYDOWN` | It says whether the key is down now, every frame |

## Three ways to read a key

`INKEY$` gives the next character of a buffer the keys write to. `_KEYHIT` gives the next code of a buffer of its
own, a key's code when it goes down and the code made negative when it goes up. `_KEYDOWN(code)` says whether a
key is down at this moment: -1 if it is, 0 if not ([The keyboard](../../reference/chapters/keyboard.md)).

This program reads all three in the same loop, and writes each one's answers in a column of its own:

<!-- begin generated: topic:input-three-ways -->
```qb64
' Shows what INKEY$, _KEYHIT and _KEYDOWN each give for the same keys: a letter, an arrow key, and an arrow key
' held down. Each has a column of its own, in the order it gave them.
CONST RIGHT_ARROW = 19712
DIM k AS STRING
DIM hit AS LONG
DIM held AS LONG
DIM wasHeld AS LONG
DIM rowInkey AS LONG
DIM rowHit AS LONG
DIM rowDown AS LONG
DIM seenHeld AS LONG

PRINT "Press a, then the up arrow key, then hold the right arrow key and let it go."
LOCATE 3, 1: PRINT "INKEY$ gave"
LOCATE 3, 28: PRINT "_KEYHIT gave"
LOCATE 3, 55: PRINT "_KEYDOWN(19712) became"
rowInkey = 5
rowHit = 5
rowDown = 5
DO
    _LIMIT 30
    k = INKEY$
    IF k <> "" THEN
        LOCATE rowInkey, 1: PRINT Describe$(k)
        rowInkey = rowInkey + 1
    END IF
    DO
        hit = _KEYHIT
        IF hit <> 0 THEN
            LOCATE rowHit, 28: PRINT hit
            rowHit = rowHit + 1
        END IF
    LOOP UNTIL hit = 0
    held = _KEYDOWN(RIGHT_ARROW)
    IF held <> wasHeld THEN
        LOCATE rowDown, 55: PRINT held
        rowDown = rowDown + 1
        wasHeld = held
        IF held THEN seenHeld = -1
    END IF
LOOP UNTIL seenHeld AND held = 0
' The key's last code may come a moment after _KEYDOWN sees it lifted.
_DELAY 0.2
DO
    hit = _KEYHIT
    IF hit <> 0 THEN
        LOCATE rowHit, 28: PRINT hit
        rowHit = rowHit + 1
    END IF
LOOP UNTIL hit = 0
SYSTEM

' Writes what INKEY$ gave so it can be read: a character in quotes, or CHR$(0) and the second character for a key
' that has no character of its own, such as an arrow key.
FUNCTION Describe$ (k AS STRING)
    IF ASC(k) = 0 THEN
        Describe$ = "CHR$(0) + " + CHR$(34) + MID$(k, 2) + CHR$(34)
    ELSE
        Describe$ = CHR$(34) + k + CHR$(34)
    END IF
END FUNCTION
```

The test types the program's keys, and compares the window it leaves with its reviewed recording. At the end the window shows:

```text
Press a, then the up arrow key, then hold the right arrow key and let it go.

INKEY$ gave                _KEYHIT gave               _KEYDOWN(19712) became

"a"                         97                        -1
CHR$(0) + "H"              -97                         0
CHR$(0) + "M"               18432
                           -18432
                            19712
                           -19712
```
<!-- end generated -->

What to look at:

- For `a`, `INKEY$` gives the character, and `_KEYHIT` gives 97 going down and -97 going up.
- An arrow key has no character. `INKEY$` gives two: `CHR$(0)`, then a letter that names the key, `"H"` for up.
  `_KEYHIT` gives 256 times that letter's code: 18432 for up, since `"H"` is 72
  ([`_KEYHIT`](../../reference/entries/_keyhit.md)).
- The held right arrow wrote one character to `INKEY$` and two codes to `_KEYHIT`, one when it went down and one
  when it came up. Only `_KEYDOWN` shows that it was held in between, and it takes the same code as `_KEYHIT`
  ([`_KEYDOWN`](../../reference/entries/_keydown.md)).

**Tip.** To tell an arrow key from a character, test `ASC(k) = 0`, as `Describe$` does, not `LEN(k) = 2`. In the
edition `next` strings are UTF-8, so a typed `é` also gives two bytes in one `INKEY$`.
<!-- src: tests\sandbox\utf8_inkey; tests\guide\topics\input-three-ways -->

## Moving while a key is held

For movement, ask `_KEYDOWN` once a frame and move a little each time the key is down. `_LIMIT 60` keeps the frames
at 60 a second, so the box moves 4 pixels a frame, 240 a second, on any machine fast enough to draw 60 frames a
second:

```qb64
    IF _KEYDOWN(RIGHT_ARROW) THEN x = x + SPEED
    IF _KEYDOWN(LEFT_ARROW) THEN x = x - SPEED
    x = _CLAMP(x, 0, WALL - SIZE)
```

<!-- begin generated: topic:input-held-keys -->
```qb64
' Moves a box while an arrow key is held down, with _KEYDOWN in a loop of frames, until the box reaches the wall.
CONST LEFT_ARROW = 19200, RIGHT_ARROW = 19712
CONST SPEED = 4, SIZE = 24, WALL = 280
DIM x AS LONG
SCREEN _NEWIMAGE(320, 120, 32)
x = 20
DO
    _LIMIT 60
    IF _KEYDOWN(RIGHT_ARROW) THEN x = x + SPEED
    IF _KEYDOWN(LEFT_ARROW) THEN x = x - SPEED
    x = _CLAMP(x, 0, WALL - SIZE)
    ' Keep INKEY$'s buffer empty: a held key wrote to it too.
    DO WHILE INKEY$ <> "": LOOP
    CLS
    _PRINTSTRING (8, 8), "Hold the right arrow key."
    LINE (WALL, 30)-(WALL + 7, 90), _RGB32(110, 110, 120), BF
    LINE (x, 48)-(x + SIZE - 1, 48 + SIZE - 1), _RGB32(255, 210, 0), BF
    _DISPLAY
LOOP UNTIL x = WALL - SIZE
_PRINTSTRING (8, 100), "The box reached the wall."
_DISPLAY
SYSTEM
```

The program runs in a window. The test compares the screen it leaves with its reviewed recording, after the steps of its script, `input-held-keys.keys`.
<!-- end generated -->

The test holds the right arrow down until the program ends, when the box reaches the wall:

![A yellow box against a gray wall, with "The box reached the wall." below](input-held-keys.png)

A key held down still writes to `INKEY$`'s buffer. The program empties it each frame with
`DO WHILE INKEY$ <> "": LOOP`, so that old keys do not wait there for the next `INKEY$` the game asks.

## The mouse

The mouse is a queue of events: each move, press and release is one. `_MOUSEINPUT` takes the next event and gives
-1, or gives 0 when the queue is empty; `_MOUSEX`, `_MOUSEY` and `_MOUSEBUTTON` then describe the event it took
([The mouse](../../reference/chapters/mouse.md)). So each frame reads every waiting event, and a click is a
button that is down in this event and was up in the one before:

```qb64
    DO WHILE _MOUSEINPUT
        mx = _MOUSEX
        my = _MOUSEY
        IF _MOUSEBUTTON(1) AND NOT wasDown THEN
            clicks = clicks + 1
            Toggle(mx, my)
        END IF
        wasDown = _MOUSEBUTTON(1)
    LOOP
```

`Toggle` finds the tile under the pixel by dividing by the tile's size, as a maze game finds the tile under the
player.

<!-- begin generated: topic:input-mouse -->
```qb64
' Reads the mouse in a loop of frames: every waiting event with WHILE _MOUSEINPUT, the position, and a click on a
' tile, which turns the tile on or off. Q ends the program.
CONST TILE = 32, COLUMNS = 8, ROWS = 4, LEFT_EDGE = 16, TOP_EDGE = 24
DIM SHARED lit(0 TO COLUMNS - 1, 0 TO ROWS - 1) AS LONG
DIM k AS STRING
DIM mx AS LONG
DIM my AS LONG
DIM wasDown AS LONG
DIM clicks AS LONG
SCREEN _NEWIMAGE(320, 200, 32)
DO
    _LIMIT 30
    k = INKEY$
    ' Read every event that waits, so that a click shorter than a frame is not missed.
    DO WHILE _MOUSEINPUT
        mx = _MOUSEX
        my = _MOUSEY
        IF _MOUSEBUTTON(1) AND NOT wasDown THEN
            clicks = clicks + 1
            Toggle(mx, my)
        END IF
        wasDown = _MOUSEBUTTON(1)
    LOOP
    DrawTiles()
    _PRINTSTRING (16, 160), "Clicks:" + STR$(clicks) + "   Mouse at" + STR$(mx) + "," + STR$(my)
    _DISPLAY
LOOP UNTIL LCASE$(k) = "q"
SYSTEM

' Turns on or off the tile under the pixel (x, y), if there is one.
SUB Toggle (x AS LONG, y AS LONG)
    DIM c AS LONG
    DIM r AS LONG
    IF x < LEFT_EDGE OR y < TOP_EDGE THEN EXIT SUB
    c = (x - LEFT_EDGE) \ TILE
    r = (y - TOP_EDGE) \ TILE
    IF c < COLUMNS AND r < ROWS THEN lit(c, r) = NOT lit(c, r)
END SUB

' Draws every tile: yellow when it is on, gray when it is off.
SUB DrawTiles
    DIM c AS LONG
    DIM r AS LONG
    DIM x AS LONG
    DIM y AS LONG
    CLS
    _PRINTSTRING (16, 8), "Click a tile. Q ends."
    FOR r = 0 TO ROWS - 1
        FOR c = 0 TO COLUMNS - 1
            x = LEFT_EDGE + c * TILE
            y = TOP_EDGE + r * TILE
            IF lit(c, r) THEN
                LINE (x, y)-(x + TILE - 2, y + TILE - 2), _RGB32(255, 210, 0), BF
            ELSE
                LINE (x, y)-(x + TILE - 2, y + TILE - 2), _RGB32(80, 80, 90), BF
            END IF
        NEXT
    NEXT
END SUB
```

The program runs in a window. The test compares the screen it leaves with its reviewed recording, after the steps of its script, `input-mouse.keys`.
<!-- end generated -->

The test clicks the first tile, a tile in the second row, and the first tile again, then moves off the tiles and
presses Q:

![A grid of gray tiles with one yellow tile, and "Clicks: 3   Mouse at 250, 150" below](input-mouse.png)

**Tip.** Read every event of the queue in each frame with `DO WHILE _MOUSEINPUT`. The shorter loop
`WHILE _MOUSEINPUT: WEND` keeps only the latest event, so a click whose press and release both came since the
last frame is lost: the latest event has the button up.
<!-- src: language/mouse "The mouse queue"; tests\corpus\screen\u01_mouse_queue; tests\guide\topics\input-mouse -->

## A game controller

QB64 numbers its input devices: 1 is the keyboard, 2 the mouse, and each game controller comes after them.
`_DEVICES` gives how many there are, and `_DEVICE$(n)` describes one; a controller's description starts with
`[CONTROLLER]` ([Game controllers and input devices](../../reference/chapters/device-input.md),
[`_DEVICE$`](../../reference/entries/_device-str.md)).

A controller's input is a queue too. `_DEVICEINPUT(n)` takes its next event; `_BUTTON(b)` and `_AXIS(a)` then read
the controller as that event left it. An axis goes from -1 to 1, with the stick at rest near 0
([`_AXIS`](../../reference/entries/_axis.md)).

<!-- begin generated: topic:input-controller -->
```qb64
' Lists the input devices, then shows which buttons of the first game controller are down and where its first two
' axes stand, until Esc.
DIM d AS LONG
DIM pad AS LONG
DIM b AS LONG
DIM down AS STRING
PRINT "Devices:"
FOR d = 1 TO _DEVICES
    PRINT d; _DEVICE$(d)
    IF pad = 0 AND LEFT$(_DEVICE$(d), 12) = "[CONTROLLER]" THEN pad = d
NEXT
IF pad = 0 THEN
    PRINT "No game controller is attached."
    END
END IF
IF _LASTAXIS(pad) < 2 THEN
    PRINT "The controller has fewer than two axes."
    END
END IF
PRINT "Press the controller's buttons and move its stick. Esc ends."
DO
    _LIMIT 30
    ' Take every event the controller has waiting; _BUTTON and _AXIS then read it as the last one left it.
    DO WHILE _DEVICEINPUT(pad): LOOP
    down = ""
    FOR b = 1 TO _LASTBUTTON(pad)
        IF _BUTTON(b) THEN down = down + STR$(b)
    NEXT
    LOCATE 12, 1
    PRINT "Buttons down:"; down; SPACE$(40)
    PRINT USING "Axis 1: ##.##   Axis 2: ##.##"; _AXIS(1); _AXIS(2)
LOOP UNTIL INKEY$ = CHR$(27)
SYSTEM
```

Not run: It needs a game controller, which the machines that run the tests do not have.
<!-- end generated -->

The tests do not run this program: the machines that run them have no controller. They build it, so it stays a
program the compiler takes.

## One question for all three

A game that reads the keys in one place, the mouse in another and the controller in a third repeats its rules
three times. Put the reading in one `FUNCTION` instead, and let the game ask it which way the player wants to go.
The answer is a value of an `ENUM`, a type with a fixed set of named values
([Enums](../../reference/chapters/enums.md)):

```qb64
ENUM Direction
    None
    Up
    Down
    Left
    Right
END ENUM
```

`None` comes first, so it is 0, the value a new variable of the type holds: "nothing was asked". The game's loop
asks until the answer is `None`, so a frame takes every step asked since the last one, in order:

```qb64
    DO
        way = WhichWay()
        IF way <> Direction.None THEN
            Walk(way)
            moves = moves + 1
        END IF
    LOOP UNTIL way = Direction.None
```

`WhichWay` reads `_KEYHIT` first, then the mouse, then the controller, and gives the first step it finds. It
remembers between calls, in `STATIC` variables, whether the button was down and whether the stick was pushed, so
that a button held or a stick held out gives one step, not one each frame.

<!-- begin generated: topic:input-layer -->
```qb64
' Walks a player to a door, one tile at a time. One FUNCTION, WhichWay, answers "which way?" from the arrow keys,
' a click on a tile, or a game controller's stick, so the game's loop asks only it.
CONST TILE = 32, COLUMNS = 8, ROWS = 4, TOP_EDGE = 24
CONST UP_ARROW = 18432, DOWN_ARROW = 20480, LEFT_ARROW = 19200, RIGHT_ARROW = 19712
CONST DOOR_COLUMN = 4, DOOR_ROW = 2

' The ways the player can ask to walk. None, the first, is 0: nothing was asked.
ENUM Direction
    None
    Up
    Down
    Left
    Right
END ENUM

DIM SHARED playerColumn AS LONG
DIM SHARED playerRow AS LONG
DIM SHARED pad AS LONG
DIM way AS Direction
DIM moves AS LONG
DIM d AS LONG

SCREEN _NEWIMAGE(COLUMNS * TILE, ROWS * TILE + 2 * TOP_EDGE, 32)
' The first game controller, if one is attached.
FOR d = 3 TO _DEVICES
    IF pad = 0 AND LEFT$(_DEVICE$(d), 12) = "[CONTROLLER]" THEN pad = d
NEXT
DO
    _LIMIT 30
    ' Every way asked since the last frame, in order.
    DO
        way = WhichWay()
        IF way <> Direction.None THEN
            Walk(way)
            moves = moves + 1
        END IF
    LOOP UNTIL way = Direction.None
    ' Keep INKEY$'s buffer empty: the arrow keys wrote to it too.
    DO WHILE INKEY$ <> "": LOOP
    DrawRoom()
    _PRINTSTRING (8, ROWS * TILE + TOP_EDGE + 8), "Moves:" + STR$(moves)
    _DISPLAY
LOOP UNTIL playerColumn = DOOR_COLUMN AND playerRow = DOOR_ROW
_PRINTSTRING (8, 4), "At the door in" + STR$(moves) + " moves."
_DISPLAY
SYSTEM

' Gives the next way the player asked to walk, from the keyboard first, then the mouse, then the controller, or
' Direction.None when nothing more waits.
FUNCTION WhichWay () RETURNS Direction
    STATIC wasDown AS LONG
    STATIC wasPushed AS LONG
    DIM hit AS LONG
    DIM down AS LONG
    DIM pushed AS LONG
    DIM x AS DOUBLE
    DIM y AS DOUBLE
    ' The keyboard: one step for each arrow key pressed. A key going up gives a negative code, which is skipped.
    DO
        hit = _KEYHIT
        SELECT CASE hit
            CASE UP_ARROW
                WhichWay = Direction.Up
                EXIT FUNCTION
            CASE DOWN_ARROW
                WhichWay = Direction.Down
                EXIT FUNCTION
            CASE LEFT_ARROW
                WhichWay = Direction.Left
                EXIT FUNCTION
            CASE RIGHT_ARROW
                WhichWay = Direction.Right
                EXIT FUNCTION
        END SELECT
    LOOP UNTIL hit = 0
    ' The mouse: one step toward the tile clicked.
    DO WHILE _MOUSEINPUT
        down = _MOUSEBUTTON(1)
        IF down AND NOT wasDown THEN
            wasDown = down
            WhichWay = Toward(_MOUSEX \ TILE, (_MOUSEY - TOP_EDGE) \ TILE)
            EXIT FUNCTION
        END IF
        wasDown = down
    LOOP
    ' The controller: one step each time the stick is pushed away from the middle.
    IF pad > 0 THEN
        DO WHILE _DEVICEINPUT(pad): LOOP
        x = _AXIS(1)
        y = _AXIS(2)
        pushed = ABS(x) > 0.5 OR ABS(y) > 0.5
        IF pushed AND NOT wasPushed THEN
            wasPushed = pushed
            IF ABS(x) > ABS(y) THEN
                IF x > 0 THEN WhichWay = Direction.Right ELSE WhichWay = Direction.Left
            ELSE
                IF y > 0 THEN WhichWay = Direction.Down ELSE WhichWay = Direction.Up
            END IF
            EXIT FUNCTION
        END IF
        wasPushed = pushed
    END IF
END FUNCTION

' Gives the way from the player toward the tile at column c, row r: across when it is further across than up or
' down, else up or down. Direction.None for the player's own tile.
FUNCTION Toward (c AS LONG, r AS LONG) RETURNS Direction
    DIM dc AS LONG
    DIM dr AS LONG
    dc = c - playerColumn
    dr = r - playerRow
    IF dc = 0 AND dr = 0 THEN
        Toward = Direction.None
    ELSEIF ABS(dc) >= ABS(dr) THEN
        IF dc > 0 THEN Toward = Direction.Right ELSE Toward = Direction.Left
    ELSE
        IF dr > 0 THEN Toward = Direction.Down ELSE Toward = Direction.Up
    END IF
END FUNCTION

' Moves the player one tile the way given, if the room goes on that way.
SUB Walk (way AS Direction)
    SELECT CASE way
        CASE Direction.Up
            IF playerRow > 0 THEN playerRow = playerRow - 1
        CASE Direction.Down
            IF playerRow < ROWS - 1 THEN playerRow = playerRow + 1
        CASE Direction.Left
            IF playerColumn > 0 THEN playerColumn = playerColumn - 1
        CASE Direction.Right
            IF playerColumn < COLUMNS - 1 THEN playerColumn = playerColumn + 1
        CASE Direction.None
    END SELECT
END SUB

' Draws the floor, the door and the player.
SUB DrawRoom
    DIM c AS LONG
    DIM r AS LONG
    CLS
    FOR r = 0 TO ROWS - 1
        FOR c = 0 TO COLUMNS - 1
            LINE (c * TILE, TOP_EDGE + r * TILE)-(c * TILE + TILE - 2, TOP_EDGE + r * TILE + TILE - 2), _RGB32(60, 60, 70), BF
        NEXT
    NEXT
    LINE (DOOR_COLUMN * TILE + 4, TOP_EDGE + DOOR_ROW * TILE)-(DOOR_COLUMN * TILE + TILE - 6, TOP_EDGE + DOOR_ROW * TILE + TILE - 2), _RGB32(150, 90, 40), BF
    CIRCLE (playerColumn * TILE + TILE \ 2, TOP_EDGE + playerRow * TILE + TILE \ 2), 11, _RGB32(255, 210, 0)
    PAINT (playerColumn * TILE + TILE \ 2, TOP_EDGE + playerRow * TILE + TILE \ 2), _RGB32(255, 210, 0)
END SUB
```

The program runs in a window. The test compares the screen it leaves with its reviewed recording, after the steps of its script, `input-layer.keys`.
<!-- end generated -->

The test presses the right arrow twice and the down arrow once, then clicks the tile below the player and twice
the tile two to its right. Each click is one step toward the tile clicked, so the player reaches the door in six
moves:

![A grid of dark tiles with the yellow player on the brown door, "At the door in 6 moves." above](input-layer.png)

## Try it in Gem Hunt

In the [Gem Hunt of the pictures guide](pictures-and-sprites.md#in-gem-hunt), `PlayMaze` reads a key with
`WaitForKey$` and turns the arrow keys into a `Direction`. Give it a `WhichWay` instead:

1. Copy `WhichWay`, `Toward` and the four arrow constants from `input-layer`. Change `Toward` to count from
   `player.col` and `player.row`, and the mouse's tile to Gem Hunt's: the column is `_MOUSEX \ TILE + 1` and the
   row `_MOUSEY \ TILE + 1`, since Gem Hunt's rows and columns start at 1 and the maze starts at the top of the
   window.
2. Add `None` as the first member of Gem Hunt's `Direction`. A `SELECT CASE` over an enum names every member, so
   `MovePlayer` needs a `CASE Direction.None` too, with `EXIT SUB` in it.
3. In `PlayMaze`, in place of `WaitForKey$` and its `SELECT CASE`, ask `WhichWay` until it gives a way, with a
   `_LIMIT 30` in the loop, and call `MovePlayer` with it. Keep a check of `INKEY$` for Esc.
4. Find the first game controller at the start, as `input-layer` does, into a `DIM SHARED pad AS LONG`.

## In the reference

- [The keyboard](../../reference/chapters/keyboard.md), [The mouse](../../reference/chapters/mouse.md) and
  [Game controllers and input devices](../../reference/chapters/device-input.md).
- [Enums](../../reference/chapters/enums.md).
- The words: [`INKEY$`](../../reference/entries/inkey-str.md), [`_KEYHIT`](../../reference/entries/_keyhit.md),
  [`_KEYDOWN`](../../reference/entries/_keydown.md), [`_MOUSEINPUT`](../../reference/entries/_mouseinput.md),
  [`_DEVICES`](../../reference/entries/_devices.md), [`_DEVICEINPUT`](../../reference/entries/_deviceinput.md),
  [`_BUTTON`](../../reference/entries/_button.md), [`_AXIS`](../../reference/entries/_axis.md).
