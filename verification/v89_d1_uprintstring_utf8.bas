$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-10): in a UTF-8 program, _UPRINTWIDTH, _UCHARPOS and _UPRINTSTRING read UTF-8 when no
' encoding is given (OpenSpec change utf8-screen, spec language/unicode-strings, "_UPRINTSTRING reads UTF-8 when
' no encoding is given"), in SCREEN 12 with its built-in font 8 by 16 pixels. It prints _UPRINTWIDTH of e with an
' acute accent with no encoding, encoding 8 and encoding 0; of a and the lone byte 195; _UCHARPOS of e with an
' acute accent and a character code page 437 lacks, with no encoding and with encoding 0; and what _UPRINTSTRING
' draws with the built-in font, as sums over a cell's pixels of POINT(x, y) times the pixel's place: for the
' character code page 437 lacks (row 1), for e with an acute accent (row 2) beside the code page 437 character
' 233 drawn by PRINT (row 3), and for the lone byte 195 after a (row 4, second cell). QB64pe rejects the first
' line; this program is judged by its output in tests\verification\diverged\.
SCREEN 12
DIM p(4) AS LONG
w1 = _UPRINTWIDTH("é"): w2 = _UPRINTWIDTH("é", 8): w3 = _UPRINTWIDTH("é", 0)
w4 = _UPRINTWIDTH("a" + CHR$(195))
n1 = _UCHARPOS("é日", p()): n2 = _UCHARPOS("é日", p(), 0)
_UPRINTSTRING (0, 0), "日"
_UPRINTSTRING (0, 16), "é"
LOCATE 3, 1: PRINT "Θ";
_UPRINTSTRING (0, 48), "a" + CHR$(195)
DIM sums(1 TO 4) AS LONG
FOR row = 1 TO 4
    x0 = 0: IF row = 4 THEN x0 = 8
    FOR y = 0 TO 15
        FOR x = 0 TO 7
            sums(row) = sums(row) + POINT(x0 + x, (row - 1) * 16 + y) * (y * 8 + x + 1)
        NEXT
    NEXT
NEXT
_DEST _CONSOLE
PRINT w1; w2; w3
PRINT w4
PRINT n1; n2
PRINT sums(1); sums(2); sums(3); sums(4)
PRINT sums(2) = sums(3)
SYSTEM
