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
