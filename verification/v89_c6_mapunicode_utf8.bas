$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-10): in a UTF-8 program, _MAPUNICODE does not change what PRINT draws with a font loaded
' by _LOADFONT (OpenSpec change utf8-screen, spec language/unicode-strings, "A loaded font draws the character's
' own glyph"). With arial.ttf in SCREEN 12, row 1 holds A printed before _MAPUNICODE 9731 TO 65 and row 2 the
' same A printed after it. It prints _MAPUNICODE(65), each row's width, and whether the two rows' pixels, summed
' as POINT(x, y) times the pixel's place, are equal. Needs Windows' arial.ttf. QB64pe rejects the first line; this
' program is judged by its output in tests\verification\diverged\.
SCREEN 12
g& = _LOADFONT("arial.ttf", 20)
_FONT g&
LOCATE 1, 1: PRINT "A";
p1 = POS(0)
_MAPUNICODE 9731 TO 65
LOCATE 2, 1: PRINT "A";
p2 = POS(0)
DIM sums(1 TO 2) AS LONG
FOR row = 1 TO 2
    FOR y = 0 TO 19
        FOR x = 0 TO 23
            sums(row) = sums(row) + POINT(x, (row - 1) * 20 + y) * (y * 24 + x + 1)
        NEXT
    NEXT
NEXT
_DEST _CONSOLE
PRINT _MAPUNICODE(65)
PRINT p1 - 1; p2 - 1
PRINT sums(1) > 0; sums(1) = sums(2)
SYSTEM
