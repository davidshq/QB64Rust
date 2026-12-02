$CONSOLE:ONLY
' The optional arguments of _UPRINTSTRING, _UPRINTWIDTH and _UCHARPOS (studies/58, R3): the clipping width,
' the encoding, the font and the image, with the default 8-by-16 font. A 32-bit image is drawn on and its lit
' pixels counted.
DIM SHARED e AS INTEGER
DIM p(1 TO 10) AS LONG
ON ERROR GOTO handler
img& = _NEWIMAGE(100, 20, 32)

PRINT "_UPRINTWIDTH by encoding"
u8$ = "A" + CHR$(&HC3) + CHR$(&HA9) + "B"
PRINT "UTF-8 A, e acute, B:"; _UPRINTWIDTH(u8$, 8); " as code page 437:"; _UPRINTWIDTH(u8$)
PRINT "invalid UTF-8:"; _UPRINTWIDTH("A" + CHR$(&HC3), 8); _UPRINTWIDTH(CHR$(&HFF) + "AB", 8)
le$ = "H" + CHR$(0) + "i" + CHR$(0)
PRINT "UTF-16 little-endian Hi:"; _UPRINTWIDTH(le$, 16)
PRINT "with the bytes FF FE first:"; _UPRINTWIDTH(CHR$(&HFF) + CHR$(&HFE) + le$, 16)
PRINT "with FE FF and big-endian Hi:"; _UPRINTWIDTH(CHR$(&HFE) + CHR$(&HFF) + CHR$(0) + "H" + CHR$(0) + "i", 16)
PRINT "an odd number of bytes:"; _UPRINTWIDTH(le$ + "x", 16)
u32$ = MKL$(72) + MKL$(105) + MKL$(33)
PRINT "UTF-32 Hi!:"; _UPRINTWIDTH(u32$, 32); " 3 bytes:"; _UPRINTWIDTH("abc", 32)
e = 0: w = _UPRINTWIDTH("a", 7): PRINT "encoding 7: error"; e
PRINT "empty text:"; _UPRINTWIDTH("", 8)

PRINT "_UPRINTWIDTH by font"
PRINT "font 8:"; _UPRINTWIDTH("abc", 0, 8); " font 14:"; _UPRINTWIDTH("abc", 0, 14); " font 9:"; _UPRINTWIDTH("abc", 0, 9)
e = 0: w = _UPRINTWIDTH("abc", 0, 1234): PRINT "font 1234: error"; e
_DEST img&
w = _UPRINTWIDTH("abc")
_DEST _CONSOLE
PRINT "font left out, on a 32-bit image:"; w

PRINT "_UPRINTSTRING"
_DEST img&
COLOR _RGB32(255, 255, 255), 0
CLS , 0: _UPRINTSTRING (0, 0), "AAAAAAAAAA": n1 = Lit(img&)
CLS , 0: _UPRINTSTRING (0, 0), "AAAAAAAAAA", 20: n2 = Lit(img&): r2 = Rightmost(img&)
CLS , 0: _UPRINTSTRING (0, 0), "AAAAAAAAAA", 0: n3 = Lit(img&)
CLS , 0: _UPRINTSTRING (0, 0), "AAAAAAAAAA", -5: n4 = Lit(img&)
_DEST _CONSOLE
PRINT "lit pixels: no width"; n1; " width 20"; n2; " rightmost x"; r2; " width 0"; n3; " width -5"; n4
other& = _NEWIMAGE(40, 20, 32)
_DEST _CONSOLE
_UPRINTSTRING (0, 0), "A", , , , other&
PRINT "image argument with _DEST the console: lit"; Lit(other&)
e = 0: _UPRINTSTRING (0, 0), "A", , 0, 8, other&: PRINT "font 8 on it: error"; e; " lit"; Lit(other&)
e = 0: _UPRINTSTRING (0, 0), "A", , 5, , other&: PRINT "encoding 5: error"; e
PRINT "_DEST is still the console:"; _DEST = _CONSOLE
e = 0: _UPRINTSTRING (0, 0), "A", , , 1234, other&
d& = _DEST: _DEST _CONSOLE
PRINT "font 1234: error"; e; " _DEST left on the image:"; d& = other&

PRINT "_UCHARPOS"
n = _UCHARPOS(u8$, p(), 8)
PRINT "UTF-8 A, e acute, B:"; n; " positions"; p(1); p(2); p(3); p(4)
n = _UCHARPOS("abc", p(), 0, 14)
PRINT "font 14:"; n; " positions"; p(1); p(2); p(3); p(4)
n = _UCHARPOS("", p())
PRINT "empty text:"; n

PRINT "a text image"
t& = _NEWIMAGE(20, 5, 0)
e = 0: _UPRINTSTRING (0, 0), "A", , , , t&
d& = _DEST: _DEST _CONSOLE
PRINT "error"; e; " _DEST left on the image:"; d& = t&
SYSTEM

handler:
e = ERR
RESUME NEXT

FUNCTION Lit& (h&)
    s& = _SOURCE: _SOURCE h&
    c& = 0
    FOR y = 0 TO _HEIGHT(h&) - 1
        FOR x = 0 TO _WIDTH(h&) - 1
            IF (POINT(x, y) AND &HFFFFFF) <> 0 THEN c& = c& + 1
        NEXT
    NEXT
    _SOURCE s&
    Lit& = c&
END FUNCTION

FUNCTION Rightmost (h&)
    s& = _SOURCE: _SOURCE h&
    r = -1
    FOR y = 0 TO _HEIGHT(h&) - 1
        FOR x = 0 TO _WIDTH(h&) - 1
            IF (POINT(x, y) AND &HFFFFFF) <> 0 AND x > r THEN r = x
        NEXT
    NEXT
    _SOURCE s&
    Rightmost = r
END FUNCTION
