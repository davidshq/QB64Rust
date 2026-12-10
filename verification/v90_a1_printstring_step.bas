$CONSOLE:ONLY
' _PRINTSTRING STEP(x, y) without an image argument counts from the destination's last point: that of PSET, of
' the last _PRINTSTRING. QB64pe draws at the offset itself (DIVERGENCES-QB64PE.md D-096). Each text is a
' full block, CHR$(219), drawn with the 8-by-8 font on a 256-color image; the corner of its lit pixels is printed.
DIM SHARED img AS LONG
img = _NEWIMAGE(320, 200, 256)
_DEST img
_FONT 8
COLOR 15, 0

PSET (100, 0), 2
_PRINTSTRING STEP(4, 4), CHR$(219)
Corner 101, 1, 160, 40, "after PSET (100, 0), STEP(4, 4):"

_PRINTSTRING (10, 60), CHR$(219)
_PRINTSTRING STEP(20, 0), CHR$(219)
Corner 19, 50, 160, 90, "after _PRINTSTRING (10, 60), STEP(20, 0):"

_PRINTSTRING (200, 120), CHR$(219)
Corner 160, 100, 319, 199, "without STEP, (200, 120):"

_DEST _CONSOLE
SYSTEM

SUB Corner (x1, y1, x2, y2, label$)
    s& = _SOURCE: _SOURCE img
    mx = -1: my = -1
    FOR y = y1 TO y2
        FOR x = x1 TO x2
            IF POINT(x, y) = 15 THEN
                IF mx = -1 OR x < mx THEN mx = x
                IF my = -1 OR y < my THEN my = y
            END IF
        NEXT
    NEXT
    _SOURCE s&
    d& = _DEST: _DEST _CONSOLE
    PRINT label$; mx; my
    _DEST d&
END SUB
