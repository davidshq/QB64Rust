$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
' Verification (2026-12-09): the group QB64RUST turns the loop over a string on, as COLLECTIONS does (OpenSpec
' change utf8-strings, design D1; spec language/unicode-strings, "The group turns the loop on"). The program's
' strings are code page 437. QB64pe rejects the first line; this program is judged by its output in
' tests\verification\diverged\.
DIM c AS LONG
FOR EACH c IN "ab": PRINT c;: NEXT
PRINT
SYSTEM
