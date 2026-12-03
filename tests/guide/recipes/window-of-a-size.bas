' A window of 640 by 360 pixels with a title of its own.
SCREEN _NEWIMAGE(640, 360, 32)
_TITLE "My Game"

PRINT "This window is"; _WIDTH; "pixels wide and"; _HEIGHT; "high."
PRINT "Text fits in"; _WIDTH \ _FONTWIDTH; "columns and"; _HEIGHT \ _FONTHEIGHT; "rows."
PRINT
PRINT "Press a key to end."
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM
