' Play a short tune, then a falling beep.
DIM f AS INTEGER

PRINT "Playing a tune..."
PLAY "T160 O4 L8 C D E F G4 G4 A A A A G2"

PRINT "And a falling beep..."
FOR f = 880 TO 220 STEP -60
    SOUND f, 0.5 ' 0.5 of a clock tick: about 1/36 of a second
NEXT
PRINT "Done."
SYSTEM
