$CONSOLE
$SCREENHIDE
' Verification (2026-12-10): the code page 437 twin of v89_c7_loaded_font_symbols (OpenSpec change utf8-screen,
' design D4). It prints the bytes 1, 3 and 127 (a smiling face, a heart and a house) with cour.ttf at 16 pixels
' in SCREEN 12, by PRINT on row 1 and by _PRINTSTRING on row 2, then the cursor's column, _PRINTWIDTH, and for
' each row a sum over its pixels of POINT(x, y) times the pixel's place. The UTF-8 program must print the same
' numbers. Needs Windows' cour.ttf.
SCREEN 12
f& = _LOADFONT("cour.ttf", 16)
_FONT f&
s$ = CHR$(1) + CHR$(3) + CHR$(127)
LOCATE 1, 1: PRINT s$;
p = POS(0)
_PRINTSTRING (0, 16), s$
w = _PRINTWIDTH(s$)
DIM sums(1 TO 2) AS LONG
FOR row = 1 TO 2
    FOR y = 0 TO 15
        FOR x = 0 TO 39
            sums(row) = sums(row) + POINT(x, (row - 1) * 16 + y) * (y * 40 + x + 1)
        NEXT
    NEXT
NEXT
_DEST _CONSOLE
PRINT p; w
PRINT sums(1); sums(2)
SYSTEM
