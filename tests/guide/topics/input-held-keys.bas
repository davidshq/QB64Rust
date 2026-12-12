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
