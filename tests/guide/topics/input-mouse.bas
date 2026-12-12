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
