$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-10): a UTF-8 program draws e with an acute accent and a character code page 437 lacks by
' _PRINTSTRING in SCREEN 12, with its built-in font 8 by 16 pixels (OpenSpec change utf8-screen, spec
' language/unicode-strings, "A built-in font draws code page 437's glyphs"). Row 2 holds the same two cells
' drawn by PRINT, e with an acute accent and ?. It prints, for each of the four cells, a sum over its pixels of
' POINT(x, y) times the pixel's place, and whether row 1's cells equal row 2's. QB64pe rejects the first line; this
' program is judged by its output in tests\verification\diverged\.
SCREEN 12
_PRINTSTRING (0, 0), "é日"
LOCATE 2, 1: PRINT "é?";
DIM sums(1 TO 2, 1 TO 2) AS LONG
FOR row = 1 TO 2
    FOR cell = 1 TO 2
        FOR y = 0 TO 15
            FOR x = 0 TO 7
                sums(row, cell) = sums(row, cell) + POINT((cell - 1) * 8 + x, (row - 1) * 16 + y) * (y * 8 + x + 1)
            NEXT
        NEXT
    NEXT
NEXT
_DEST _CONSOLE
PRINT sums(1, 1); sums(1, 2); sums(2, 1); sums(2, 2)
PRINT sums(1, 1) = sums(2, 1); sums(1, 2) = sums(2, 2)
SYSTEM
