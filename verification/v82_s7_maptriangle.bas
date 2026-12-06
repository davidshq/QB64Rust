$CONSOLE:ONLY
' _MAPTRIANGLE in 2-D beyond its page (studies/58, section 4.5): how many pixels a triangle covers with and without
' _SEAMLESS, source points outside the source image (the image repeats), the destination left out (_DEST), and the
' same triangle drawn twice with _SEAMLESS beside its twin that shares an edge. Images of 256 colors, no window.
src& = _NEWIMAGE(4, 4, 256)
_DEST src&
FOR y = 0 TO 3
    FOR x = 0 TO 3
        PSET (x, y), 1 + x + 4 * y
    NEXT
NEXT

d& = _NEWIMAGE(20, 20, 256)
_MAPTRIANGLE (0, 0)-(3, 0)-(0, 3), src& TO (0, 0)-(9, 0)-(0, 9), d&
Say "plain: " + STR$(Count(d&)) + " pixels"
_DEST d&: CLS: _DEST src&
_MAPTRIANGLE _SEAMLESS(0, 0)-(3, 0)-(0, 3), src& TO (0, 0)-(9, 0)-(0, 9), d&
Say "_SEAMLESS: " + STR$(Count(d&)) + " pixels"

_DEST d&: CLS: _DEST src&
_MAPTRIANGLE (0, 0)-(7, 0)-(0, 7), src& TO (0, 0)-(7, 0)-(0, 7), d&
_SOURCE d&
r$ = ""
FOR x = 0 TO 7: r$ = r$ + STR$(POINT(x, 0)): NEXT
Say "source points to (7, 0) on a 4 by 4 image, row 0:" + r$
r$ = ""
FOR y = 0 TO 7: r$ = r$ + STR$(POINT(0, y)): NEXT
Say "column 0:" + r$
_SOURCE src&

_DEST d&: CLS
_MAPTRIANGLE (0, 0)-(3, 0)-(0, 3), src& TO (0, 0)-(9, 0)-(0, 9)
Say "destination left out, _DEST the image: " + STR$(Count(d&)) + " pixels"

CLS
_MAPTRIANGLE (0, 0)-(3, 0)-(0, 3), src& TO (0, 0)-(9, 0)-(0, 9)
_MAPTRIANGLE (3, 0)-(3, 3)-(0, 3), src& TO (9, 0)-(9, 9)-(0, 9)
Say "a square of two triangles: " + STR$(Count(d&)) + " pixels"
CLS
_MAPTRIANGLE _SEAMLESS(0, 0)-(3, 0)-(0, 3), src& TO (0, 0)-(9, 0)-(0, 9)
_MAPTRIANGLE _SEAMLESS(3, 0)-(3, 3)-(0, 3), src& TO (9, 0)-(9, 9)-(0, 9)
Say "the square with _SEAMLESS: " + STR$(Count(d&)) + " pixels"
SYSTEM

FUNCTION Count& (h&)
    s& = _SOURCE
    _SOURCE h&
    n& = 0
    FOR y = 0 TO _HEIGHT(h&) - 1
        FOR x = 0 TO _WIDTH(h&) - 1
            IF POINT(x, y) <> 0 THEN n& = n& + 1
        NEXT
    NEXT
    _SOURCE s&
    Count& = n&
END FUNCTION

SUB Say (t$)
    d& = _DEST
    _DEST _CONSOLE
    PRINT t$
    _DEST d&
END SUB
