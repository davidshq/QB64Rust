$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): a character outside code page 437 in SCREEN 12 (OpenSpec change utf8-screen, spec
' language/unicode-strings, "A built-in font draws code page 437's glyphs", "A character outside code page 437").
' The built-in font draws it as '?': the program prints the cursor's column after the two characters, then for
' each cell a sum over its pixels of POINT(x, y) times the pixel's place in the cell, and whether the two sums are
' equal. QB64pe rejects the first line; this program is judged by its output in tests\verification\diverged\.
SCREEN 12
LOCATE 1, 1: PRINT "日?";
p = POS(0)
DIM sums(1 TO 2) AS LONG
FOR cell = 1 TO 2
    FOR y = 0 TO 15
        FOR x = 0 TO 7
            sums(cell) = sums(cell) + POINT((cell - 1) * 8 + x, y) * (y * 8 + x + 1)
        NEXT
    NEXT
NEXT
_DEST _CONSOLE
PRINT p
PRINT sums(1); sums(2); sums(1) = sums(2)
SYSTEM
