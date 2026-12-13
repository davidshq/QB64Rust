'$ENCODING:UTF8
$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-09): the twin of v88_c2_same_text, a code page 437 program in a UTF-8 file (OpenSpec change
' utf8-strings, design D4; spec language/unicode-strings, "The same text in both programs" and "A control byte in a
' code page 437 program"). Each byte is one character, whose code point is its code page 437 character's; a byte
' below 32 and 127 are their own number. QB64pe rejects the second line; this program is judged by its output in
' tests\verification\diverged\.
DIM c AS LONG
FOR EACH c IN "é─": PRINT c;: NEXT
PRINT
FOR EACH c IN "░▒▓ ÿ": PRINT c;: NEXT
PRINT
' The smiling face is stored as the byte 1, so here it is the code point 1.
FOR EACH c IN "☺": PRINT c: NEXT
FOR EACH c IN CHR$(3): PRINT c: NEXT
FOR EACH c IN CHR$(0) + CHR$(31) + CHR$(127) + CHR$(128) + CHR$(255): PRINT c;: NEXT
PRINT
SYSTEM
