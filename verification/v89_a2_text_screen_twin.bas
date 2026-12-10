$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): the code page 437 twin of v89_a1_text_screen (OpenSpec change utf8-screen, design
' D9). It prints an accent, a box line and n with a tilde with CHR$ on the text screen, then the cursor's column
' and the three cells read back with SCREEN(row, column). The UTF-8 program must print the same numbers.
SCREEN 0
LOCATE 1, 1: PRINT CHR$(130); CHR$(196); CHR$(164);
p = POS(0)
a = SCREEN(1, 1): b = SCREEN(1, 2): c = SCREEN(1, 3): d = SCREEN(1, 4)
_DEST _CONSOLE
PRINT p
PRINT a; b; c; d
SYSTEM
