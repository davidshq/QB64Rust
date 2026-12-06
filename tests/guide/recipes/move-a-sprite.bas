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
