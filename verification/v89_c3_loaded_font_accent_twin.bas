$CONSOLE
$SCREENHIDE
' Verification (2026-12-10): the code page 437 twin of v89_c2_loaded_font_accent (OpenSpec change utf8-screen,
' design D9). It prints CHR$(130), e with an acute accent, with cour.ttf at 16 pixels in SCREEN 12, by PRINT on
' row 1 and by _PRINTSTRING on row 2, then the cursor's column, and for each row a sum over its pixels of
' POINT(x, y) times the pixel's place. The UTF-8 program must print the same numbers. Needs Windows' cour.ttf.
SCREEN 12
f& = _LOADFONT("cour.ttf", 16)
_FONT f&
LOCATE 1, 1: PRINT CHR$(130);
p = POS(0)
_PRINTSTRING (0, 16), CHR$(130)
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
