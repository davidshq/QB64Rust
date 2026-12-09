$STRINGS:UTF8
$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-09): the same text in a UTF-8 program (OpenSpec change utf8-strings, design D4; spec
' language/unicode-strings, "A character is a code point", "The same text in both programs"). Its twin,
' v88_c3_same_text_twin, is a code page 437 program and prints the same code points. QB64pe rejects the first
' line; this program is judged by its output in tests\verification\diverged\.
DIM c AS LONG
FOR EACH c IN "é─": PRINT c;: NEXT
PRINT
FOR EACH c IN "░▒▓ ÿ": PRINT c;: NEXT
PRINT
SYSTEM
