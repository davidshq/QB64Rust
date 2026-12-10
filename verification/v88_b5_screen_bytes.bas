$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): a UTF-8 program prints "é" on the text screen (OpenSpec changes utf8-strings and
' utf8-screen, spec language/unicode-strings, "The text screen stores code page 437 bytes"). The
' screen holds one character, the code page 437 byte 130, read back with SCREEN(row, column). QB64pe rejects the
' first line; this program is judged by its output in tests\verification\diverged\.
SCREEN 0
LOCATE 1, 1: PRINT "é";
a = SCREEN(1, 1): b = SCREEN(1, 2): c = SCREEN(1, 3)
_DEST _CONSOLE
PRINT a; b; c
SYSTEM
