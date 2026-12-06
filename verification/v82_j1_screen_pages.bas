$CONSOLE
$SCREENHIDE
' SCREEN's pages, what a change of mode clears, the color flag of the function SCREEN, and LOCATE's cursor
' arguments (studies/58, R3). Each runs on the hidden screen; the output goes to the console.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

SCREEN 13
PSET (1, 1), 4
SCREEN 13
_SOURCE 0: p = POINT(1, 1)
Say "SCREEN 13 twice: pixel" + STR$(p)
SCREEN 12: SCREEN 13
_SOURCE 0: p = POINT(1, 1)
Say "SCREEN 12, then 13: pixel" + STR$(p)

PSET (1, 1), 4
SCREEN 13, , 1, 0
d1& = _DEST: s1& = _SOURCE: v& = _DISPLAY
PSET (2, 2), 5
_SOURCE 0: p0 = POINT(2, 2): q0 = POINT(1, 1)
_SOURCE d1&: p1 = POINT(2, 2): q1 = POINT(1, 1)
Say "SCREEN 13, , 1, 0: _DEST is _SOURCE" + STR$(d1& = s1&) + ", _DISPLAY is another image" + STR$(v& <> d1&)
Say "  page 0 pixels" + STR$(q0) + STR$(p0) + ", page 1 pixels" + STR$(q1) + STR$(p1)
SCREEN 13, , 0
_SOURCE d1&: p1 = POINT(2, 2)
Say "SCREEN 13, , 0: page 1 keeps its pixel" + STR$(p1)
e = 0: SCREEN 13, , 200, 0: d200& = _DEST
Say "SCREEN 13, , 200, 0: error" + STR$(e) + ", width" + STR$(_WIDTH(d200&))
SCREEN 13, , 0, 0
PALETTE 4, 63
_SOURCE d1&: c = _PALETTECOLOR(4, d1&)
Say "PALETTE on page 0, entry 4 of page 1: " + HEX$(c)
e = 0: SCREEN 13, , -1: Say "active page -1: error" + STR$(e)
e = 0: SCREEN 13, , 0, -1: Say "visual page -1: error" + STR$(e)
SCREEN 12: SCREEN 13
e = 0: SCREEN 13, , 1, 0
_SOURCE _DEST: p1 = POINT(2, 2)
Say "after a change of mode, page 1 again: pixel" + STR$(p1) + ", the same handle" + STR$(_DEST = d1&)
SCREEN 13, , 0, 0

SCREEN 1, 0: c0 = _PALETTECOLOR(1, 0)
SCREEN 2: SCREEN 1, 1: c1 = _PALETTECOLOR(1, 0)
Say "SCREEN 1, 0 and SCREEN 1, 1: entry 1 " + HEX$(c0) + " " + HEX$(c1)

SCREEN 0
SCREEN 0, , 1, 0
LOCATE 1, 1: PRINT "B";
SCREEN 0, , 0, 0
LOCATE 1, 1: PRINT "A";
a = SCREEN(1, 1)
SCREEN 0, , 1
b = SCREEN(1, 1)
SCREEN 0, , 0, 0
Say "text pages: page 0 has" + STR$(a) + ", page 1 has" + STR$(b)

COLOR 14, 1: LOCATE 2, 1: PRINT "C";
COLOR 20, 2: LOCATE 2, 2: PRINT "D";
COLOR 7, 0
Say "color flag: COLOR 14, 1 gives" + STR$(SCREEN(2, 1, 1)) + ", COLOR 20, 2 gives" + STR$(SCREEN(2, 2, 1)) + ", flag 0 gives" + STR$(SCREEN(2, 1, 0)) + ", flag 2 gives" + STR$(SCREEN(2, 1, 2))
SCREEN 12
COLOR 10: LOCATE 3, 1: PRINT "E";
Say "SCREEN 12: character" + STR$(SCREEN(3, 1)) + ", flag 1" + STR$(SCREEN(3, 1, 1)) + ", a blank cell" + STR$(SCREEN(3, 5)) + STR$(SCREEN(3, 5, 1))
SCREEN 0

LOCATE 5, 5
LOCATE , , 1: r = CSRLIN: c = POS(0)
Say "LOCATE , , 1 leaves the cursor at" + STR$(r) + STR$(c)
e = 0: LOCATE , , 0, 0, 31: Say "LOCATE , , 0, 0, 31: error" + STR$(e)
e = 0: LOCATE , , 2: Say "cursor 2: error" + STR$(e)
e = 0: LOCATE , , -1: Say "cursor -1: error" + STR$(e)
e = 0: LOCATE , , , 32: Say "start 32: error" + STR$(e)
e = 0: LOCATE , , , 0, 32: Say "stop 32: error" + STR$(e)
e = 0: LOCATE , , , 7: Say "start alone: error" + STR$(e)
SCREEN 13
e = 0: LOCATE , , 1, 0, 7: Say "SCREEN 13, LOCATE , , 1, 0, 7: error" + STR$(e)
SYSTEM

handler:
e = ERR
RESUME NEXT

SUB Say (t$)
    d& = _DEST
    _DEST _CONSOLE
    PRINT t$
    _DEST d&
END SUB
