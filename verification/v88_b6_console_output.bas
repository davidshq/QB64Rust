$STRINGS:UTF8
$CONSOLE:ONLY
' Verification (2026-12-09): a UTF-8 console program prints "é" to a redirected output (OpenSpec change
' utf8-strings, spec language/unicode-strings, "A program's output holds the string's bytes"). The recording holds
' the bytes 0xC3 0xA9 and a line end, as v88_a5_console_bytes, which prints the same bytes with CHR$. QB64pe rejects
' the first line; this program is judged by its output in tests\verification\diverged\.
PRINT "é"
SYSTEM
