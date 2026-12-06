$CONSOLE
$SCREENHIDE
' The ranges of the color words and what a value outside them does (studies/58, section 4.2 c): _RGB32 and
' _RGBA32, _HSB32 and _HSBA32 and their round trip, PALETTE in each screen mode, PALETTE USING with -1, and COLOR
' in each screen mode. LOCATE is in v82_q2. Each runs on the hidden screen; the output goes to the console.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

Say "_RGB32(300, -5, 128): " + HEX$(_RGB32(300, -5, 128))
Say "_RGBA32(1, 2, 3, 300): " + HEX$(_RGBA32(1, 2, 3, 300)) + ", alpha -1: " + HEX$(_RGBA32(1, 2, 3, -1))
Say "_RGB32(256): " + HEX$(_RGB32(256)) + ", _RGB32(-1): " + HEX$(_RGB32(-1)) + ", _RGB32(5, 300): " + HEX$(_RGB32(5, 300))
Say "_RGB32(1.6, 2.4, 2.5): " + HEX$(_RGB32(1.6, 2.4, 2.5))

Say "_HSB32(0, 100, 100): " + HEX$(_HSB32(0, 100, 100)) + ", hue 360: " + HEX$(_HSB32(360, 100, 100))
Say "hue 400: " + HEX$(_HSB32(400, 100, 100)) + ", hue -30: " + HEX$(_HSB32(-30, 100, 100))
Say "saturation 150: " + HEX$(_HSB32(120, 150, 100)) + ", -10: " + HEX$(_HSB32(120, -10, 100))
Say "brightness 150: " + HEX$(_HSB32(120, 100, 150)) + ", -10: " + HEX$(_HSB32(120, 100, -10))
Say "_HSBA32 alpha 50: " + HEX$(_HSBA32(0, 100, 100, 50)) + ", 150: " + HEX$(_HSBA32(0, 100, 100, 150)) + ", -10: " + HEX$(_HSBA32(0, 100, 100, -10))
c~& = _HSB32(200, 50, 75)
Say "_HSB32(200, 50, 75): " + HEX$(c~&) + ", back:" + STR$(_HUE32(c~&)) + STR$(_SATURATION32(c~&)) + STR$(_BRIGHTNESS32(c~&))
c~& = _HSB32(33.3, 66.6, 99.9)
Say "_HSB32(33.3, 66.6, 99.9): " + HEX$(c~&) + ", back:" + STR$(_HUE32(c~&)) + STR$(_SATURATION32(c~&)) + STR$(_BRIGHTNESS32(c~&))
c~& = _RGB32(10, 200, 99)
Say "_RGB32(10, 200, 99) through HSB and back: " + HEX$(_HSB32(_HUE32(c~&), _SATURATION32(c~&), _BRIGHTNESS32(c~&)))

Say "PALETTE in each mode: the entry's color after PALETTE 1, v, or the error"
DIM m(9) AS INTEGER
m(0) = 0: m(1) = 1: m(2) = 2: m(3) = 7: m(4) = 8: m(5) = 9: m(6) = 10: m(7) = 11: m(8) = 12: m(9) = 13
DIM v(9) AS LONG
v(0) = 0: v(1) = 5: v(2) = 8: v(3) = 15: v(4) = 63: v(5) = 64: v(6) = &H3F3F3F: v(7) = &H404040: v(8) = -1: v(9) = &H3F0000
FOR i = 0 TO 9
    SCREEN m(i)
    t$ = "SCREEN" + STR$(m(i)) + ":"
    FOR j = 0 TO 9
        e = 0: PALETTE 1, v(j)
        IF e THEN t$ = t$ + " e" + LTRIM$(STR$(e)) ELSE t$ = t$ + " " + HEX$(_PALETTECOLOR(1, 0))
    NEXT
    Say t$
NEXT
SCREEN 13
e = 0: PALETTE 256, 1: Say "SCREEN 13, PALETTE 256, 1: error" + STR$(e)
e = 0: PALETTE -1, 1: Say "SCREEN 13, PALETTE -1, 1: error" + STR$(e)
SCREEN 0
e = 0: PALETTE 16, 1: Say "SCREEN 0, PALETTE 16, 1: error" + STR$(e)

SCREEN 13
DIM p(255) AS LONG
FOR i = 0 TO 255: p(i) = -1: NEXT
p(1) = 63: p(3) = -2
PALETTE 2, 21: PALETTE 3, 22: PALETTE 4, 23
p(4) = 0
e = 0: PALETTE USING p()
Say "PALETTE USING, element 1 is 63, 2 is -1, 3 is -2, 4 is 0: error" + STR$(e) + ", entries " + HEX$(_PALETTECOLOR(1, 0)) + " " + HEX$(_PALETTECOLOR(2, 0)) + " " + HEX$(_PALETTECOLOR(3, 0)) + " " + HEX$(_PALETTECOLOR(4, 0))
DIM s(9) AS LONG
e = 0: PALETTE USING s(): Say "PALETTE USING of a LONG array of 10 elements: error" + STR$(e)
DIM q(15) AS INTEGER
FOR i = 0 TO 15: q(i) = -1: NEXT
q(4) = 1
PALETTE 5, 21
e = 0: PALETTE USING q(4)
Say "PALETTE USING q(4) of an INTEGER array: error" + STR$(e) + ", entry 0 " + HEX$(_PALETTECOLOR(0, 0)) + ", entry 5 " + HEX$(_PALETTECOLOR(5, 0))

Say "COLOR in each mode: the error of COLOR f, then of COLOR , b"
Say "  the values: 1, 3, 8, 15, 16, 31, 32, 63, 64, 255, 256, -1"
DIM f(11) AS LONG
f(0) = 1: f(1) = 3: f(2) = 8: f(3) = 15: f(4) = 16: f(5) = 31: f(6) = 32: f(7) = 63: f(8) = 64: f(9) = 255: f(10) = 256: f(11) = -1
FOR i = 0 TO 9
    SCREEN m(i)
    t$ = "SCREEN" + STR$(m(i)) + ": f"
    FOR j = 0 TO 11
        e = 0: COLOR f(j): t$ = t$ + STR$(e)
    NEXT
    t$ = t$ + "; b"
    FOR j = 0 TO 11
        e = 0: COLOR , f(j): t$ = t$ + STR$(e)
    NEXT
    Say t$
NEXT
SCREEN 0: COLOR 20, 3
Say "SCREEN 0, COLOR 20, 3: _DEFAULTCOLOR" + STR$(_DEFAULTCOLOR) + ", _BACKGROUNDCOLOR" + STR$(_BACKGROUNDCOLOR)
COLOR , 12
Say "SCREEN 0, COLOR , 12: _BACKGROUNDCOLOR" + STR$(_BACKGROUNDCOLOR)
FOR i = 1 TO 6
    SCREEN m(i)
    COLOR , 4
    Say "SCREEN" + STR$(m(i)) + ", COLOR , 4: _BACKGROUNDCOLOR" + STR$(_BACKGROUNDCOLOR) + ", entries 0 and 4 " + HEX$(_PALETTECOLOR(0, 0)) + " " + HEX$(_PALETTECOLOR(4, 0))
NEXT
SCREEN 1: COLOR 4, 0
c0~& = _PALETTECOLOR(1, 0)
COLOR 4, 1
Say "SCREEN 1, COLOR 4, 0 then COLOR 4, 1: entry 0 " + HEX$(_PALETTECOLOR(0, 0)) + ", entry 1 " + HEX$(c0~&) + " then " + HEX$(_PALETTECOLOR(1, 0))
SCREEN 13: COLOR 200, 100
Say "SCREEN 13, COLOR 200, 100: _DEFAULTCOLOR" + STR$(_DEFAULTCOLOR) + ", _BACKGROUNDCOLOR" + STR$(_BACKGROUNDCOLOR)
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
