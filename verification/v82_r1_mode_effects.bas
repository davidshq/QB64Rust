$CONSOLE
$SCREENHIDE
' How the kind of image changes what the drawing and color words do (studies/58, section 4.2 d): POINT on a text
' screen and off the image, _PRINTMODE and _PRINTWIDTH on a text image, PSET and PRESET in the monochrome modes,
' the palette and blending words on an image of the wrong kind, the alpha of a new 32-bit image before and after
' CLS, and _CLEARCOLOR on a text image. Each runs on the hidden screen; the output goes to the console.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

SCREEN 0
e = 0: p = POINT(1, 1): Say "SCREEN 0, POINT(1, 1): error" + STR$(e)
e = 0: p = POINT(0): Say "SCREEN 0, POINT(0): error" + STR$(e)
SCREEN 13
PSET (1, 1), 4
Say "SCREEN 13, POINT off the image:" + STR$(POINT(-1, 0)) + STR$(POINT(320, 0)) + STR$(POINT(0, 200)) + STR$(POINT(0, -1)) + ", on it" + STR$(POINT(1, 1))
b& = _NEWIMAGE(10, 10, 32)
_SOURCE b&
Say "32-bit image, POINT off the image:" + STR$(POINT(-1, 0)) + STR$(POINT(10, 10)) + ", on it" + STR$(POINT(0, 0))
_SOURCE 0
WINDOW (0, 0)-(100, 100)
Say "SCREEN 13 with WINDOW, POINT(200, 200):" + STR$(POINT(200, 200))
WINDOW

t& = _NEWIMAGE(80, 25, 0)
e = 0: _PRINTMODE _KEEPBACKGROUND, t&: Say "text image, _PRINTMODE _KEEPBACKGROUND: error" + STR$(e)
e = 0: _PRINTMODE _ONLYBACKGROUND, t&: Say "text image, _PRINTMODE _ONLYBACKGROUND: error" + STR$(e)
e = 0: _PRINTMODE _FILLBACKGROUND, t&: Say "text image, _PRINTMODE _FILLBACKGROUND: error" + STR$(e)
e = 0: x = _PRINTMODE(t&): Say "text image, _PRINTMODE(): error" + STR$(e) + ", value" + STR$(x)
g& = _NEWIMAGE(40, 30, 256)
e = 0: x = _PRINTMODE(g&): Say "256-color image, _PRINTMODE():" + STR$(x) + ", error" + STR$(e)
Say "_PRINTWIDTH on a text image: Hello" + STR$(_PRINTWIDTH("Hello", t&)) + ", empty" + STR$(_PRINTWIDTH("", t&))
SCREEN 0
Say "SCREEN 0, _PRINTWIDTH(" + CHR$(34) + "Hello there" + CHR$(34) + "):" + STR$(_PRINTWIDTH("Hello there"))
SCREEN 13
Say "SCREEN 13, _PRINTWIDTH(" + CHR$(34) + "Hello" + CHR$(34) + "):" + STR$(_PRINTWIDTH("Hello"))

DIM md(3) AS INTEGER
md(1) = 2: md(2) = 11: md(3) = 12
FOR s = 1 TO 3
    SCREEN md(s)
    PSET (1, 1), 5: PSET (2, 1), 1: PSET (3, 1), 0: PSET (4, 1), 255: PSET (5, 1), -1
    PRESET (6, 1), 7: PSET (7, 1): PRESET (8, 1)
    e = 0: PSET (9, 1), 256: e9 = e
    LINE (0, 3)-(4, 3), 6
    t$ = "SCREEN" + STR$(md(s)) + ": PSET 5, 1, 0, 255, -1 give"
    FOR k = 1 TO 5: t$ = t$ + STR$(POINT(k, 1)): NEXT
    t$ = t$ + "; PRESET 7, PSET, PRESET give" + STR$(POINT(6, 1)) + STR$(POINT(7, 1)) + STR$(POINT(8, 1))
    t$ = t$ + "; PSET 256 error" + STR$(e9) + " gives" + STR$(POINT(9, 1)) + "; LINE 6 gives" + STR$(POINT(2, 3))
    Say t$
NEXT
SCREEN 2
Say "SCREEN 2, _PALETTECOLOR of entries 0, 1, 5: " + HEX$(_PALETTECOLOR(0, 0)) + " " + HEX$(_PALETTECOLOR(1, 0)) + " " + HEX$(_PALETTECOLOR(5, 0))

SCREEN 0
b& = _NEWIMAGE(10, 10, 32): g& = _NEWIMAGE(10, 10, 256): t& = _NEWIMAGE(80, 25, 0)
e = 0: _BLEND g&: Say "_BLEND of a 256-color image: error" + STR$(e)
e = 0: _DONTBLEND g&: Say "_DONTBLEND of a 256-color image: error" + STR$(e)
e = 0: x = _BLEND(g&): Say "_BLEND() of a 256-color image: error" + STR$(e) + ", value" + STR$(x)
e = 0: _BLEND t&: Say "_BLEND of a text image: error" + STR$(e)
e = 0: x = _BLEND(t&): Say "_BLEND() of a text image: error" + STR$(e) + ", value" + STR$(x)
e = 0: _COPYPALETTE b&, g&: Say "_COPYPALETTE from a 32-bit image: error" + STR$(e)
e = 0: _COPYPALETTE g&, b&: Say "_COPYPALETTE to a 32-bit image: error" + STR$(e)
e = 0: _COPYPALETTE g&, t&: Say "_COPYPALETTE to a text image: error" + STR$(e)
e = 0: _PALETTECOLOR 1, _RGB32(1, 2, 3), b&: Say "_PALETTECOLOR on a 32-bit image: error" + STR$(e)
e = 0: x~& = _PALETTECOLOR(1, b&): Say "_PALETTECOLOR() of a 32-bit image: error" + STR$(e)
e = 0: _PALETTECOLOR 256, _RGB32(1, 2, 3), g&: Say "_PALETTECOLOR entry 256: error" + STR$(e)
e = 0: _PALETTECOLOR -1, _RGB32(1, 2, 3), g&: Say "_PALETTECOLOR entry -1: error" + STR$(e)
e = 0: x~& = _PALETTECOLOR(256, g&): Say "_PALETTECOLOR() entry 256: error" + STR$(e)
e = 0: _PALETTECOLOR 15, _RGB32(1, 2, 3), t&: Say "_PALETTECOLOR entry 15 of a text image: error" + STR$(e)
e = 0: _PALETTECOLOR 16, _RGB32(1, 2, 3), t&: Say "_PALETTECOLOR entry 16 of a text image: error" + STR$(e)
e = 0: x~& = _PALETTECOLOR(16, t&): Say "_PALETTECOLOR() entry 16 of a text image: error" + STR$(e)

n& = _NEWIMAGE(10, 10, 32)
_SOURCE n&: _DEST n&
c0~& = POINT(0, 0)
CLS
c1~& = POINT(0, 0)
COLOR , _RGBA32(1, 2, 3, 100): CLS
c2~& = POINT(0, 0)
CLS , _RGBA32(4, 5, 6, 7)
c3~& = POINT(0, 0)
_SOURCE 0: _DEST 0
Say "new 32-bit image: " + HEX$(c0~&) + ", _ALPHA32" + STR$(_ALPHA32(c0~&)) + ", _ALPHA" + STR$(_ALPHA(c0~&, n&))
Say "after CLS: " + HEX$(c1~&) + "; with COLOR , _RGBA32(1, 2, 3, 100): " + HEX$(c2~&) + "; CLS , _RGBA32(4, 5, 6, 7): " + HEX$(c3~&)
Say "new 32-bit image, _BACKGROUNDCOLOR: " + HEX$(_BACKGROUNDCOLOR(_NEWIMAGE(2, 2, 32)))

t& = _NEWIMAGE(80, 25, 0)
e = 0: x = _CLEARCOLOR(t&): Say "text image, _CLEARCOLOR(): error" + STR$(e) + ", value" + STR$(x)
e = 0: _CLEARCOLOR 3, t&: Say "text image, _CLEARCOLOR 3: error" + STR$(e) + ", then" + STR$(_CLEARCOLOR(t&))
e = 0: _CLEARCOLOR 16, t&: Say "text image, _CLEARCOLOR 16: error" + STR$(e) + ", then" + STR$(_CLEARCOLOR(t&))
e = 0: _CLEARCOLOR _NONE, t&: Say "text image, _CLEARCOLOR _NONE: error" + STR$(e) + ", then" + STR$(_CLEARCOLOR(t&))
g& = _NEWIMAGE(10, 10, 256)
e = 0: _CLEARCOLOR 300, g&: Say "256-color image, _CLEARCOLOR 300: error" + STR$(e) + ", then" + STR$(_CLEARCOLOR(g&))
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
