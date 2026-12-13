$STRINGS:UTF8
$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-09): an old data file in a UTF-8 program (OpenSpec change utf8-strings, spec library/text,
' "An old data file in a UTF-8 program"): the byte 0x82, code page 437's é, is read from a file and converted.
' QB64pe rejects the first line; this program is judged by its output in tests\verification\diverged\.
IMPORT Text
f$ = "v88_d3_old.dat"
OPEN f$ FOR OUTPUT AS #1: PRINT #1, CHR$(130);: CLOSE #1
OPEN f$ FOR BINARY AS #1: s$ = SPACE$(LOF(1)): GET #1, , s$: CLOSE #1
KILL f$
PRINT LEN(s$); Text.Cp437ToUtf8$(s$) = "é"; LEN(Text.Cp437ToUtf8$(s$))
SYSTEM
