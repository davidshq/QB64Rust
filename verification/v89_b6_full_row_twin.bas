$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): the code page 437 side of "A full row" (OpenSpec change utf8-screen, spec
' language/unicode-strings, "Widths count characters"). 79 letters and one byte fill the 80 columns of row 1, and
' CSRLIN then gives 2, since the cursor is held at the right edge. 79 letters and the two bytes of an accent's UTF-8
' encoding do not fit: the item moves to row 2. Each line gives CSRLIN, SCREEN(1, 80) and SCREEN(2, 1).
SCREEN 0
CLS: LOCATE 1, 1: PRINT STRING$(79, "a"); CHR$(130);
r1 = CSRLIN: a1 = SCREEN(1, 80): b1 = SCREEN(2, 1)
CLS: LOCATE 1, 1: PRINT STRING$(79, "a"); CHR$(195) + CHR$(169);
r2 = CSRLIN: a2 = SCREEN(1, 80): b2 = SCREEN(2, 1)
_DEST _CONSOLE
PRINT r1; a1; b1
PRINT r2; a2; b2
SYSTEM
