$STRINGS:UTF8
$CONSOLE:ONLY
' Verification (2026-12-09): a UTF-8 program's string literals and DATA items in a UTF-8 file (OpenSpec change
' utf8-strings, spec language/unicode-strings, "Text of a UTF-8 file in a UTF-8 program" and "What keeps counting
' bytes"; spec compiler/source-encoding, "A UTF-8 program with no settings file" and "A heart in a UTF-8 program").
' The file declares no encoding: in a UTF-8 program a file of the main file's folder is UTF-8. QB64pe rejects the
' first line; this program is judged by its output in tests\verification\diverged\.
DIM a AS STRING, b AS STRING, s AS STRING
PRINT LEN("日本")
PRINT LEN("─"); ASC("─")
PRINT LEN("日")
PRINT LEN("♥")
READ a, b
PRINT LEN(a); LEN(b)
s = "é"
PRINT LEN(LEFT$(s, 1)); ASC(s)
PRINT UCASE$("aé") = "Aé"
PRINT LEN(CHR$(196))
PRINT INSTR("Zürich", "r"); MID$("Zürich", 4, 1)
SYSTEM
DATA café, "naïve"
