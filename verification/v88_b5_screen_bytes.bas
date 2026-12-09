$STRINGS:UTF8
$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): a UTF-8 program prints "é" on the text screen (OpenSpec change utf8-strings, spec
' language/unicode-strings, "The screen draws bytes"). The screen holds the two characters of the bytes 195 and
' 169, read back with SCREEN(row, column). QB64pe rejects the first line; this program is judged by its output in
' tests\verification\diverged\.
SCREEN 0
LOCATE 1, 1: PRINT "é";
a = SCREEN(1, 1): b = SCREEN(1, 2): c = SCREEN(1, 3)
_DEST _CONSOLE
PRINT a; b; c
SYSTEM
