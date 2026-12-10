$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-10): a UTF-8 program prints e with an acute accent with cour.ttf at 16 pixels, a font
' loaded with _LOADFONT, in SCREEN 12, by PRINT on row 1 and by _PRINTSTRING on row 2 (OpenSpec change
' utf8-screen, spec language/unicode-strings, "The same pixels as a code page 437 program"). Its twin,
' v89_c3_loaded_font_accent_twin, prints CHR$(130) and must print the same numbers: the cursor's column, and for
' each row a sum over its pixels of POINT(x, y) times the pixel's place. Needs Windows' cour.ttf. QB64pe rejects
' the first line; this program is judged by its output in tests\verification\diverged\.
SCREEN 12
f& = _LOADFONT("cour.ttf", 16)
_FONT f&
LOCATE 1, 1: PRINT "é";
p = POS(0)
_PRINTSTRING (0, 16), "é"
DIM sums(1 TO 2) AS LONG
FOR row = 1 TO 2
    FOR y = 0 TO 15
        FOR x = 0 TO 19
            sums(row) = sums(row) + POINT(x, (row - 1) * 16 + y) * (y * 20 + x + 1)
        NEXT
    NEXT
NEXT
_DEST _CONSOLE
PRINT p
PRINT sums(1); sums(2)
SYSTEM
