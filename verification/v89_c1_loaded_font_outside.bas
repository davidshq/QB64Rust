$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-10): a UTF-8 program prints with arial.ttf, a font loaded with _LOADFONT, in SCREEN 12
' (OpenSpec change utf8-screen, spec language/unicode-strings, "A loaded font draws the character's own glyph").
' Row 1 holds Z with a caron, which code page 437 has not; row 2 holds ?; row 3 the lone byte 195, which is no
' character; row 4 the character U+FFFD itself. It prints whether the cursor moved by the width _UPRINTWIDTH gives
' Z with a caron, each row's width, and comparisons of each row's pixels, summed as POINT(x, y) times the pixel's
' place. Needs Windows' arial.ttf. QB64pe rejects the first line; this program is judged by its output in
' tests\verification\diverged\.
SCREEN 12
g& = _LOADFONT("arial.ttf", 20)
_FONT g&
LOCATE 1, 1: PRINT "Ž";
p1 = POS(0)
LOCATE 2, 1: PRINT "?";
p2 = POS(0)
LOCATE 3, 1: PRINT CHR$(195);
p3 = POS(0)
LOCATE 4, 1: PRINT CHR$(239) + CHR$(191) + CHR$(189);
p4 = POS(0)
w = _UPRINTWIDTH("Ž", 8)
DIM sums(1 TO 4) AS LONG
FOR row = 1 TO 4
    FOR y = 0 TO 19
        FOR x = 0 TO 23
            sums(row) = sums(row) + POINT(x, (row - 1) * 20 + y) * (y * 24 + x + 1)
        NEXT
    NEXT
NEXT
_DEST _CONSOLE
PRINT g& > 0
PRINT p1 - 1 = w
PRINT p1 - 1; p2 - 1; p3 - 1; p4 - 1
PRINT sums(1) > 0; sums(1) <> sums(2)
PRINT sums(3) = sums(4); sums(3) = sums(2); sums(4) > 0
SYSTEM
