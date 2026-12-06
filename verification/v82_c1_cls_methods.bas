$CONSOLE:ONLY
' What CLS clears with each method (studies/58, R3). A text image of 80 by 25 with VIEW PRINT 5 TO 10, and a
' 256-color image of 160 by 160 with VIEW (20, 20)-(59, 59) and VIEW PRINT 5 TO 10 (its font is 8 by 16, so
' rows 5 to 10 are pixel rows 64 to 159). Each is filled, then cleared, and the program prints what is left.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

PRINT "text image, VIEW PRINT 5 TO 10"
t& = _NEWIMAGE(80, 25, 0)
FOR m = -1 TO 2
    FillText t&
    _DEST t&
    IF m = -1 THEN CLS ELSE CLS m
    r = CSRLIN
    _DEST _CONSOLE
    IF m = -1 THEN PRINT "CLS:  "; ELSE PRINT "CLS"; m; ":";
    PRINT " rows still full:"; TextRows$(t&); " cursor row"; r
NEXT
FillText t&
_DEST t&
CLS , 1
a = SCREEN(5, 1, 1)
_DEST _CONSOLE
PRINT "CLS , 1: attribute of row 5 is"; a

PRINT "256-color image, VIEW (20, 20)-(59, 59), VIEW PRINT 5 TO 10"
g& = _NEWIMAGE(160, 160, 256)
_DEST g&
VIEW (20, 20)-(59, 59)
VIEW PRINT 5 TO 10
FOR m = -1 TO 2
    FillGraphics g&
    _DEST g&
    IF m = -1 THEN CLS ELSE CLS m
    _SOURCE g&
    x = POINT(0): y = POINT(1)
    _DEST _CONSOLE
    IF m = -1 THEN PRINT "CLS:  "; ELSE PRINT "CLS"; m; ":";
    PRINT " left in the view"; Count(g&, 20, 20, 59, 59, 1); " above the view"; Count(g&, 0, 0, 159, 19, 1);
    PRINT " rows 5-10 outside the view"; Count(g&, 60, 64, 159, 159, 1); " cursor"; x; y
NEXT
FillGraphics g&
_DEST g&
CLS 0, 4
_DEST _CONSOLE
PRINT "CLS 0, 4: pixels 4:"; Count(g&, 0, 0, 159, 159, 4)

PRINT "errors"
_DEST g&
e = 0: CLS 3
_DEST _CONSOLE: PRINT "CLS 3: error"; e
_DEST g&
e = 0: CLS 0, 256
_DEST _CONSOLE: PRINT "CLS 0, 256 on 256 colors: error"; e

PRINT "32-bit image"
h& = _NEWIMAGE(20, 20, 32)
_DEST h&
CLS , _RGBA32(10, 20, 30, 0)
_SOURCE h&
c~& = POINT(5, 5)
_DEST _CONSOLE
PRINT "CLS , _RGBA32(10, 20, 30, 0): pixel "; HEX$(c~&)

PRINT "the third argument"
CLS 0, 7, g&
d = _DEST = _CONSOLE
PRINT "CLS 0, 7, g& from the console: pixels 7:"; Count(g&, 0, 0, 159, 159, 7); " _DEST is the console"; d
SYSTEM

handler:
e = ERR
RESUME NEXT

SUB FillText (t&)
    _DEST t&
    VIEW PRINT
    FOR r = 1 TO 25
        LOCATE r, 1: PRINT "x";
    NEXT
    VIEW PRINT 5 TO 10
    _DEST _CONSOLE
END SUB

FUNCTION TextRows$ (t&)
    _SOURCE t&
    s$ = ""
    FOR r = 1 TO 25
        IF SCREEN(r, 1) = 120 THEN s$ = s$ + STR$(r)
    NEXT
    TextRows$ = s$
END FUNCTION

SUB FillGraphics (g&)
    _DEST g&
    VIEW
    LINE (0, 0)-(159, 159), 1, BF
    VIEW (20, 20)-(59, 59)
    _DEST _CONSOLE
END SUB

FUNCTION Count (g&, x1, y1, x2, y2, c)
    _SOURCE g&
    _DEST g&
    VIEW
    n = 0
    FOR y = y1 TO y2
        FOR x = x1 TO x2
            IF POINT(x, y) = c THEN n = n + 1
        NEXT
    NEXT
    VIEW (20, 20)-(59, 59)
    _DEST _CONSOLE
    Count = n
END FUNCTION
