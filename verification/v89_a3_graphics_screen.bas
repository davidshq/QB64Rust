$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): a UTF-8 program prints an accent, a box line and n with a tilde in SCREEN 12, with its
' built-in font 8 by 16 pixels (OpenSpec change utf8-screen, spec language/unicode-strings, "An accent in SCREEN
' 12"). Its twin, v89_a4_graphics_screen_twin, prints the same characters with CHR$ and must print the same
' numbers: the cursor's column, the cells read back with SCREEN(row, column), and for each cell a sum over its
' pixels of POINT(x, y) times the pixel's place in the cell. QB64pe rejects the first line; this program is
' judged by its output in tests\verification\diverged\.
SCREEN 12
LOCATE 1, 1: PRINT "é─ñ";
p = POS(0)
a = SCREEN(1, 1): b = SCREEN(1, 2): c = SCREEN(1, 3)
DIM sums(1 TO 3) AS LONG
FOR cell = 1 TO 3
    FOR y = 0 TO 15
        FOR x = 0 TO 7
            sums(cell) = sums(cell) + POINT((cell - 1) * 8 + x, y) * (y * 8 + x + 1)
        NEXT
    NEXT
NEXT
_DEST _CONSOLE
PRINT p
PRINT a; b; c
PRINT sums(1); sums(2); sums(3)
SYSTEM
