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
