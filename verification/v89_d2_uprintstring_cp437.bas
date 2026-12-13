$CONSOLE
$SCREENHIDE
' Verification (2026-12-10): in a code page 437 program, _UPRINTWIDTH and _UPRINTSTRING keep QB64pe's behavior
' (OpenSpec change utf8-screen, spec language/unicode-strings, "A code page 437 program"), in SCREEN 12 with its
' built-in font 8 by 16 pixels. With no encoding, the two bytes 195 and 169 are two characters. With encoding 8,
' a and the lone byte 195 are no valid UTF-8, so _UPRINTWIDTH gives 0 and _UPRINTSTRING draws nothing. It prints
' the widths and the sum over the first two cells of POINT(x, y).
SCREEN 12
w1 = _UPRINTWIDTH(CHR$(195) + CHR$(169))
w2 = _UPRINTWIDTH("a" + CHR$(195), 8)
_UPRINTSTRING (0, 0), "a" + CHR$(195), , 8
s = 0
FOR y = 0 TO 15
    FOR x = 0 TO 15
        s = s + POINT(x, y)
    NEXT
NEXT
_DEST _CONSOLE
PRINT w1; w2
PRINT s
SYSTEM
