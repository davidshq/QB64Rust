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
