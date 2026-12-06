$CONSOLE:ONLY
DIM i AS INTEGER

PRINT "Get ready..."
FOR i = 3 TO 1 STEP -1
    PRINT i
    _DELAY 1 ' wait one second
NEXT
PRINT "Go!"
SYSTEM
