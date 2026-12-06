$CONSOLE
$SCREENHIDE
' _NEWIMAGE and PAINT beyond their pages (studies/58, section 4.5): _NEWIMAGE's error 5 for a size below 1 and a
' mode that is none, what an image made with no mode takes from _DEST, and the font of each mode; PAINT's border
' left out, a start on the border, STEP, and a tile string in SCREEN 13, 1, 2 and 12. Each runs on the hidden
' screen; the output goes to the console.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

DATA 0,10,32, 10,0,32, -5,10,32, 10,10,3, 10,10,6, 10,10,14, 10,10,255, 10,10,33, 10,10,-1
FOR k = 1 TO 9
    READ w, h, m
    e = 0: i& = _NEWIMAGE(w, h, m)
    Say "_NEWIMAGE(" + LTRIM$(STR$(w)) + "," + STR$(h) + "," + STR$(m) + "): error" + STR$(e)
NEXT

SCREEN 13
COLOR 4, 2
PALETTE 4, 63
_CLEARCOLOR 9
_PRINTMODE _KEEPBACKGROUND
n& = _NEWIMAGE(30, 20)
o& = _NEWIMAGE(30, 20, 256)
FOR k = 1 TO 2
    IF k = 1 THEN h& = n&: t$ = "no mode after SCREEN 13:" ELSE h& = o&: t$ = "mode 256 after SCREEN 13:"
    e = 0: v& = _PIXELSIZE(h&): t$ = t$ + " _PIXELSIZE" + STR$(v&) + ErrNote$
    e = 0: v& = _FONT(h&): t$ = t$ + ", _FONT" + STR$(v&) + ErrNote$
    e = 0: v& = _DEFAULTCOLOR(h&): t$ = t$ + ", _DEFAULTCOLOR" + STR$(v&) + ErrNote$
    e = 0: v& = _BACKGROUNDCOLOR(h&): t$ = t$ + ", _BACKGROUNDCOLOR" + STR$(v&) + ErrNote$
    e = 0: v& = _PALETTECOLOR(4, h&): t$ = t$ + ", palette 4 " + HEX$(v&) + ErrNote$
    e = 0: v& = _CLEARCOLOR(h&): t$ = t$ + ", _CLEARCOLOR" + STR$(v&) + ErrNote$
    e = 0: v& = _PRINTMODE(h&): t$ = t$ + ", _PRINTMODE" + STR$(v&) + ErrNote$
    Say t$
NEXT
SCREEN 0
t& = _NEWIMAGE(20, 10)
Say "no mode after SCREEN 0: _PIXELSIZE" + STR$(_PIXELSIZE(t&)) + ", _WIDTH" + STR$(_WIDTH(t&))
DATA 0,1,2,7,8,9,10,11,12,13,256,32
r$ = ""
FOR k = 1 TO 12
    READ m
    f& = _NEWIMAGE(80, 60, m)
    r$ = r$ + STR$(m) + ":" + LTRIM$(STR$(_FONTWIDTH(_FONT(f&)))) + "x" + LTRIM$(STR$(_FONTHEIGHT(_FONT(f&))))
    _FREEIMAGE f&
NEXT
Say "font of each mode:" + r$

SCREEN 13
LINE (2, 2)-(12, 8), 9, B
PAINT (5, 5), 9
Say "PAINT with no border, color 9 inside a box of 9: " + Row$(5, 0, 14)
CLS
LINE (2, 2)-(12, 8), 9, B
PAINT (2, 5), 14, 9
Say "PAINT started on the border: " + Row$(5, 0, 14)
CLS
LINE (2, 2)-(12, 8), 9, B
PSET (4, 4), 1
PAINT STEP(1, 1), 14, 9
Say "PAINT STEP(1, 1) after PSET (4, 4): " + Row$(5, 0, 14)

DATA 13,1,2,12
FOR k = 1 TO 4
    READ m
    SCREEN m
    b = 3: IF m = 2 THEN b = 1
    LINE (0, 0)-(19, 11), b, B
    PAINT (5, 5), CHR$(&H12) + CHR$(&HC4) + CHR$(&HF0) + CHR$(&H0F) + CHR$(&H81), b
    Say "SCREEN" + STR$(m) + ", tile &H12 &HC4 &HF0 &H0F &H81, rows 1 to 6:"
    FOR y = 1 TO 6
        Say "  " + Row$(y, 0, 19)
    NEXT
NEXT
e = 0: PAINT (5, 5), "", 1: Say "PAINT with an empty tile: error" + STR$(e)
SCREEN 0
e = 0: PAINT (5, 5), 1: Say "PAINT in SCREEN 0: error" + STR$(e)
SYSTEM

handler:
e = ERR
RESUME NEXT

FUNCTION ErrNote$
    IF e THEN ErrNote$ = " (error" + STR$(e) + ")" ELSE ErrNote$ = ""
END FUNCTION

FUNCTION Row$ (y AS LONG, x1 AS LONG, x2 AS LONG)
    r$ = ""
    FOR x& = x1 TO x2
        r$ = r$ + LTRIM$(STR$(POINT(x&, y))) + " "
    NEXT
    Row$ = RTRIM$(r$)
END FUNCTION

SUB Say (t$)
    d& = _DEST
    _DEST _CONSOLE
    PRINT t$
    _DEST d&
END SUB
