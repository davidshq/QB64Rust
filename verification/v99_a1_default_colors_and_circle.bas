$CONSOLE
$SCREENHIDE
' The 16 default colors of each screen mode, and what CIRCLE's aspect and angles do. Each runs on the hidden
' screen; the output goes to the console.
DIM SHARED e AS INTEGER
DIM i AS INTEGER, j AS INTEGER
ON ERROR GOTO handler

DIM m(9) AS INTEGER
m(0) = 0: m(1) = 1: m(2) = 2: m(3) = 7: m(4) = 8: m(5) = 9: m(6) = 10: m(7) = 11: m(8) = 12: m(9) = 13
Say "The default palette, entries 0 to 15"
FOR i = 0 TO 9
    SCREEN m(i)
    t$ = "SCREEN" + STR$(m(i)) + ":"
    FOR j = 0 TO 15: t$ = t$ + " " + RIGHT$(HEX$(_PALETTECOLOR(j, 0)), 6): NEXT
    Say t$
NEXT
SCREEN _NEWIMAGE(320, 200, 256)
t$ = "256-color image:"
FOR j = 0 TO 15: t$ = t$ + " " + RIGHT$(HEX$(_PALETTECOLOR(j, 0)), 6): NEXT
Say t$

Say "CIRCLE of radius 60 with no aspect: pixels from the center to the right, left, top and bottom edge"
FOR i = 1 TO 9
    SCREEN m(i)
    CIRCLE (100, 100), 60, 1
    Say "SCREEN" + STR$(m(i)) + ":" + Extent$(100, 100)
NEXT
SCREEN _NEWIMAGE(320, 200, 256): CIRCLE (100, 100), 60, 1
Say "256-color image:" + Extent$(100, 100)
SCREEN _NEWIMAGE(320, 200, 32): CIRCLE (100, 100), 60, _RGB32(255, 0, 0)
Say "32-bit image:" + Extent$(100, 100)

Say "CIRCLE of radius 60 with an aspect, SCREEN 12"
SCREEN 12
DIM a(8) AS SINGLE
a(0) = .25: a(1) = .5: a(2) = 1: a(3) = 1.5: a(4) = 2: a(5) = 4: a(6) = 0: a(7) = -.25: a(8) = -2
FOR i = 0 TO 8
    CLS
    CIRCLE (100, 100), 60, 1, , , a(i)
    Say "aspect" + STR$(a(i)) + ":" + Extent$(100, 100)
NEXT

Say "Arcs of radius 60, SCREEN 12: lit at the upper right, upper left, lower left and lower right; lit inside there"
Arc "0 to 1.5708", 0, 1.5708
Arc "1.5708 to 3.1416", 1.5708, 3.1416
Arc "3.1416 to 4.7124", 3.1416, 4.7124
Arc "4.7124 to 1.5708", 4.7124, 1.5708
Arc "-.7854 to 2.3562", -.7854, 2.3562
Arc ".7854 to -2.3562", .7854, -2.3562
Arc "-.7854 to -2.3562", -.7854, -2.3562
CLS: CIRCLE (100, 100), 60, 1, 3.1416
Say "start 3.1416, no end:" + ArcLit$
CLS: CIRCLE (100, 100), 60, 1, , 3.1416
Say "no start, end 3.1416:" + ArcLit$

Say "The error of an angle"
e = 0: CIRCLE (100, 100), 60, 1, 0, 6.28: Say "end 6.28:" + STR$(e)
e = 0: CIRCLE (100, 100), 60, 1, 0, 6.3: Say "end 6.3:" + STR$(e)
e = 0: CIRCLE (100, 100), 60, 1, 6.3, 1: Say "start 6.3:" + STR$(e)
e = 0: CIRCLE (100, 100), 60, 1, -6.3, 1: Say "start -6.3:" + STR$(e)
e = 0: CIRCLE (100, 100), 60, 1, 0, 2 * _PI: Say "end 2 * _PI:" + STR$(e)
s! = 2 * _PI
e = 0: CIRCLE (100, 100), 60, 1, 0, s!: Say "end 2 * _PI in a SINGLE:" + STR$(e)
SCREEN 0
e = 0: CIRCLE (100, 100), 60, 1: Say "SCREEN 0:" + STR$(e)

SCREEN 12
COLOR 5: CIRCLE (100, 100), 60
Say "COLOR 5, no color:" + STR$(POINT(160, 100))
PSET STEP(3, 4), 9
Say "PSET STEP(3, 4) after the circle lights (103, 104):" + STR$(POINT(103, 104))
SYSTEM

handler:
e = ERR
RESUME NEXT

' The distance from the center to the farthest lit pixel of the center's row and column.
FUNCTION Extent$ (cx AS INTEGER, cy AS INTEGER)
    DIM k AS INTEGER, r AS INTEGER, l AS INTEGER, t AS INTEGER, b AS INTEGER
    FOR k = 0 TO 99
        IF Lit%(cx + k, cy) THEN r = k
        IF Lit%(cx - k, cy) THEN l = k
        IF Lit%(cx, cy - k) THEN t = k
        IF Lit%(cx, cy + k) THEN b = k
    NEXT
    Extent$ = STR$(r) + STR$(l) + STR$(t) + STR$(b)
END FUNCTION

' Whether a pixel is not the background's.
FUNCTION Lit% (x AS INTEGER, y AS INTEGER)
    DIM c AS _UNSIGNED LONG
    c = POINT(x, y)
    Lit% = (c AND &HFFFFFF) <> 0
END FUNCTION

' Draws an arc and says what is lit.
SUB Arc (label$, a!, b!)
    CLS
    CIRCLE (100, 100), 60, 1, a!, b!
    Say label$ + ":" + ArcLit$
END SUB

' At the upper right, upper left, lower left and lower right: 1 when the arc is lit, then 1 when a line inside is.
FUNCTION ArcLit$
    DIM q AS INTEGER, sx AS INTEGER, sy AS INTEGER, dx AS INTEGER, dy AS INTEGER, n AS INTEGER, t AS STRING
    DIM u AS STRING
    FOR q = 0 TO 3
        sx = 1: IF q = 1 OR q = 2 THEN sx = -1
        sy = -1: IF q >= 2 THEN sy = 1
        ' A few degrees from the diagonal, toward the vertical, so that an arc ending on the diagonal shows its side.
        n = 0
        FOR dx = 36 TO 41: FOR dy = 43 TO 48
                IF Lit%(100 + sx * dx, 100 + sy * dy) THEN n = 1
        NEXT: NEXT
        t = t + STR$(n)
        n = 0
        FOR dx = 18 TO 22: FOR dy = 18 TO 22
                IF Lit%(100 + sx * dx, 100 + sy * dy) THEN n = 1
        NEXT: NEXT
        u = u + STR$(n)
    NEXT
    ArcLit$ = t + "; inside" + u
END FUNCTION

SUB Say (t$)
    d& = _DEST
    _DEST _CONSOLE
    PRINT t$
    _DEST d&
END SUB
