$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): a UTF-8 program prints an accent, a box line and n with a tilde on the text screen
' (OpenSpec change utf8-screen, spec language/unicode-strings, "The same screen as a code page 437 program"). Its
' twin, v89_a2_text_screen_twin, prints the same characters with CHR$ and must print the same numbers. QB64pe
' rejects the first line; this program is judged by its output in tests\verification\diverged\.
SCREEN 0
LOCATE 1, 1: PRINT "é─ñ";
p = POS(0)
a = SCREEN(1, 1): b = SCREEN(1, 2): c = SCREEN(1, 3): d = SCREEN(1, 4)
_DEST _CONSOLE
PRINT p
PRINT a; b; c; d
SYSTEM
