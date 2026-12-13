'$ENCODING:UTF8
$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-09): COLLECTIONS does not choose the program's strings (OpenSpec change utf8-strings,
' design D1; spec language/unicode-strings, "The feature does not choose the program's strings"). Nothing chooses
' them, so they are code page 437: the UTF-8 "é" of this file is stored as one byte. QB64pe rejects the second
' line; this program is judged by its output in tests\verification\diverged\.
PRINT LEN("é")
SYSTEM
