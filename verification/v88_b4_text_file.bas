$STRINGS:UTF8
$CONSOLE:ONLY
' Verification (2026-12-09): a UTF-8 program writes a UTF-8 text line and reads it back (OpenSpec change
' utf8-strings, spec language/unicode-strings, "A text file holds the string's bytes"). The file's bytes are
' printed as numbers. QB64pe rejects the first line; this program is judged by its output in
' tests\verification\diverged\.
DIM s AS STRING, i AS LONG, b AS STRING * 1
OPEN "v88_b4_text_file.tmp" FOR OUTPUT AS #1
PRINT #1, "東京"
CLOSE #1
OPEN "v88_b4_text_file.tmp" FOR BINARY AS #1
PRINT LOF(1)
FOR i = 1 TO LOF(1)
    GET #1, , b
    PRINT ASC(b);
NEXT
PRINT
CLOSE #1
OPEN "v88_b4_text_file.tmp" FOR INPUT AS #1
LINE INPUT #1, s
CLOSE #1
KILL "v88_b4_text_file.tmp"
PRINT LEN(s); s = "東京"
SYSTEM
