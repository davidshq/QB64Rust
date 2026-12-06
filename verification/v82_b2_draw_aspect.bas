$CONSOLE
$SCREENHIDE
' DRAW in the old screen modes (studies/58, R3). For each mode the program draws from (50, 50) and prints the
' end point of R10, D10 and E10, then of R10 turned by A1 (90 degrees) and by TA45.
_DEST _CONSOLE
FOR m = 1 TO 13
    SELECT CASE m
        CASE 1, 2, 7, 8, 9, 10, 11, 12, 13
            SCREEN m
            r$ = End$("R10") + End$("D10") + End$("E10") + End$("A1 R10") + End$("TA45 R10")
            _DEST _CONSOLE
            PRINT "SCREEN"; m; ":"; r$
    END SELECT
NEXT
SCREEN _NEWIMAGE(100, 100, 256)
r$ = End$("R10") + End$("A1 R10") + End$("TA45 R10")
_DEST _CONSOLE
PRINT "256 colors:"; r$
SCREEN _NEWIMAGE(100, 100, 32)
r$ = End$("R10") + End$("A1 R10") + End$("TA45 R10")
_DEST _CONSOLE
PRINT "32-bit:"; r$
SYSTEM

FUNCTION End$ (cmd$)
    _DEST 0: _SOURCE 0
    DRAW "TA0 BM50,50 " + cmd$
    End$ = " " + cmd$ + " (" + LTRIM$(STR$(POINT(0))) + "," + LTRIM$(STR$(POINT(1))) + ")"
END FUNCTION
