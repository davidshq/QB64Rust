$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): a code page 437 program prints the two bytes of the UTF-8 encoding of an accent
' (OpenSpec change utf8-screen, spec language/unicode-strings, "A code page 437 program"). Each byte is one
' character: the cursor moves two positions and the cells hold 195 and 169, as before the change.
SCREEN 0
LOCATE 1, 1: PRINT CHR$(195) + CHR$(169);
p = POS(0)
a = SCREEN(1, 1): b = SCREEN(1, 2)
_DEST _CONSOLE
PRINT p
PRINT a; b
SYSTEM
