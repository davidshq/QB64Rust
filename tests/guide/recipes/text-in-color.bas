' Text in the 16 colors of a text screen, and on colored backgrounds.
DIM c AS INTEGER

FOR c = 0 TO 15
    COLOR c, 0
    IF c = 0 THEN COLOR 0, 7 ' black text needs a light background to be seen
    PRINT USING "Color ##: "; c;
    PRINT "The quick brown fox"
NEXT

COLOR 15, 1: PRINT " White on blue ";
COLOR 0, 2: PRINT " Black on green ";
COLOR 14, 4: PRINT " Yellow on red "
COLOR 7, 0
PRINT
PRINT "Press a key to end."
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM
