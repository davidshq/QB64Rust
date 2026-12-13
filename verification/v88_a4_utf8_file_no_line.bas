$CONSOLE:ONLY
' Verification (2026-12-09): a UTF-8 file with no '$ENCODING line, whose string holds a character outside
' code page 437 (OpenSpec change utf8-strings). QB64pe reads a file's bytes as they are.
PRINT LEN("日")
PRINT ASC("日"); ASC(MID$("日", 2)); ASC(MID$("日", 3))
SYSTEM
