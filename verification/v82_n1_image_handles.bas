$CONSOLE:ONLY
' Handles and defaults of the image, font and color words (studies/58, R5): what each word takes when its handle is
' left out, what 0 means, and what a handle of a freed image raises. _DEST is a 256-color image whose palette
' entry 1 is set, _SOURCE a 32-bit image of another size. Each line is built while they are set and printed by
' Say, which prints on the console and sets _DEST back.
DIM SHARED e AS LONG
ON ERROR GOTO handler
a& = _NEWIMAGE(40, 30, 256)
b& = _NEWIMAGE(50, 20, 32)
f& = _NEWIMAGE(10, 10, 32): _FREEIMAGE f&
_PALETTECOLOR 1, _RGB32(10, 20, 30), a&
_DEST b&: PSET (3, 4), _RGB32(1, 2, 3)
_DEST a&: _SOURCE b&

Say "left out"
Say "_WIDTH, _HEIGHT:" + N(_WIDTH) + N(_HEIGHT) + " of _DEST:" + N(_WIDTH(a&)) + N(_HEIGHT(a&)) + " of _SOURCE:" + N(_WIDTH(b&)) + N(_HEIGHT(b&))
Say "_PIXELSIZE:" + N(_PIXELSIZE) + " of _DEST:" + N(_PIXELSIZE(a&)) + " of _SOURCE:" + N(_PIXELSIZE(b&))
Say "_RED, _GREEN, _BLUE, _ALPHA of 1:" + N(_RED(1)) + N(_GREEN(1)) + N(_BLUE(1)) + N(_ALPHA(1))
Say "_RED32 of POINT(3, 4):" + N(_RED32(POINT(3, 4))) + N(_GREEN32(POINT(3, 4))) + N(_BLUE32(POINT(3, 4)))
Say "_RGB(10, 20, 30):" + N(_RGB(10, 20, 30)) + " with _DEST:" + N(_RGB(10, 20, 30, a&)) + " with _SOURCE:" + N(_RGB(10, 20, 30, b&) AND &HFFFFFF)
Say "_DEFAULTCOLOR:" + N(_DEFAULTCOLOR) + " of _DEST:" + N(_DEFAULTCOLOR(a&)) + " of _SOURCE:" + N(_DEFAULTCOLOR(b&) AND &HFFFFFF)
Say "_FONT:" + N(_FONT) + " of _DEST:" + N(_FONT(a&)) + " of _SOURCE:" + N(_FONT(b&))
Say "_BLEND:" + N(_BLEND) + " of _SOURCE:" + N(_BLEND(b&))
_FONT 16
Say "after _FONT 16, of _DEST:" + N(_FONT(a&)) + " of _SOURCE:" + N(_FONT(b&))
_FONT 8
Say "_FONTWIDTH, _FONTHEIGHT:" + N(_FONTWIDTH) + N(_FONTHEIGHT) + " of font 16:" + N(_FONTWIDTH(16)) + N(_FONTHEIGHT(16))
_PRINTSTRING (0, 0), "A"
Say "_PRINTSTRING: pixels drawn on _DEST:" + N(Count(a&) > 0) + " on _SOURCE:" + N(Count(b&))
_CLEARCOLOR 1
Say "_CLEARCOLOR 1, on _DEST:" + N(_CLEARCOLOR(a&)) + N(_CLEARCOLOR) + " on _SOURCE:" + N(_CLEARCOLOR(b&))

Say "handle 0"
_DEST 0: _SOURCE 0
Say "_DEST and _SOURCE after _DEST 0 and _SOURCE 0:" + N(_DEST) + N(_SOURCE)
Say "_WIDTH(0), _HEIGHT(0):" + N(_WIDTH(0)) + N(_HEIGHT(0)) + " _PIXELSIZE(0):" + N(_PIXELSIZE(0))
Say "_RED, _GREEN, _BLUE of 1 on 0:" + N(_RED(1, 0)) + N(_GREEN(1, 0)) + N(_BLUE(1, 0))
Say "_FONT(0), _DEFAULTCOLOR(0):" + N(_FONT(0)) + N(_DEFAULTCOLOR(0))

Say "a freed image"
_DEST a&: _SOURCE b&
e = 0: x& = _WIDTH(f&): Say "_WIDTH:" + N(e)
e = 0: x& = _HEIGHT(f&): Say "_HEIGHT:" + N(e)
e = 0: x& = _PIXELSIZE(f&): Say "_PIXELSIZE:" + N(e)
e = 0: x& = _RED(1, f&): Say "_RED:" + N(e)
e = 0: x& = _ALPHA(1, f&): Say "_ALPHA:" + N(e)
e = 0: x~& = _RGB(1, 2, 3, f&): Say "_RGB:" + N(e)
e = 0: x& = _DEFAULTCOLOR(f&): Say "_DEFAULTCOLOR:" + N(e)
e = 0: x& = _FONT(f&): Say "_FONT():" + N(e)
e = 0: _FONT 8, f&: Say "_FONT 8, h:" + N(e)
e = 0: x& = _BLEND(f&): Say "_BLEND():" + N(e)
e = 0: _BLEND f&: Say "_BLEND h:" + N(e)
e = 0: x& = _CLEARCOLOR(f&): Say "_CLEARCOLOR():" + N(e)
e = 0: _CLEARCOLOR 0, f&: Say "_CLEARCOLOR c, h:" + N(e)
e = 0: _PRINTSTRING (0, 0), "A", f&: Say "_PRINTSTRING:" + N(e)
e = 0: _COPYPALETTE f&, a&: Say "_COPYPALETTE:" + N(e)
e = 0: _PUTIMAGE , b&, f&: Say "_PUTIMAGE:" + N(e)
e = 0: _FREEIMAGE f&: Say "_FREEIMAGE:" + N(e)
e = 0: _SOURCE f&: Say "_SOURCE:" + N(e) + N(_SOURCE = b&)
e = 0: _DEST f&: Say "_DEST:" + N(e) + N(_DEST = a&)
e = 0: x& = _WIDTH(-12345): Say "_WIDTH(-12345):" + N(e)
SYSTEM

handler:
e = ERR
RESUME NEXT

FUNCTION N$ (v AS _INTEGER64)
    N$ = STR$(v)
END FUNCTION

SUB Say (s AS STRING)
    DIM d AS LONG
    d = _DEST
    _DEST _CONSOLE
    PRINT s
    _DEST d
END SUB

FUNCTION Count& (h AS LONG)
    DIM x AS LONG, y AS LONG, c AS LONG, old AS LONG
    old = _SOURCE: _SOURCE h
    FOR y = 0 TO _HEIGHT(h) - 1
        FOR x = 0 TO _WIDTH(h) - 1
            IF POINT(x, y) <> 0 THEN c = c + 1
        NEXT
    NEXT
    _SOURCE old
    Count& = c
END FUNCTION
