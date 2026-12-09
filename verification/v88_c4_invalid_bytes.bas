$STRINGS:UTF8
$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-09): the table of bytes that are no character in a UTF-8 program (OpenSpec change
' utf8-strings, designs D4 and D9; spec language/unicode-strings, "Bytes that are no character"). Each row is the
' bytes in hex, then the code points the loop gives: an invalid byte is one character, 65533, and the next starts
' at the next byte. QB64pe rejects the first line; this program is judged by its output in
' tests\verification\diverged\.
DIM c AS LONG
PRINT "half a character";
FOR EACH c IN "a" + CHR$(195) + "b": PRINT c;: NEXT
PRINT
PRINT "cut short";
FOR EACH c IN LEFT$("日", 2): PRINT c;: NEXT
PRINT
DIM row AS STRING
DO
    READ row
    IF row = "end" THEN EXIT DO
    Show row
LOOP
SYSTEM

' Valid: the first and last of each length.
DATA "00","7F","C2 80","DF BF","E0 A0 80","EF BF BF","F0 90 80 80","F4 8F BF BF"
' Valid: around the surrogates.
DATA "ED 9F BF","EE 80 80"
' A byte that starts no sequence: a lone continuation byte, C0, C1, F5 to FF.
DATA "80","BF","C0 80","C1 BF","F5 80 80 80","F8 88 80 80 80","FE","FF"
' Longer than needed.
DATA "E0 80 80","E0 9F BF","F0 80 80 80","F0 8F BF BF"
' A surrogate.
DATA "ED A0 80","ED BF BF"
' Above 1114111.
DATA "F4 90 80 80","F7 BF BF BF"
' Cut short, at the end and before another character.
DATA "C3","E6 97","F0 9F 98","E6 97 41","F0 9F 41"
' Two characters, the first cut short by a byte that starts another.
DATA "C3 C3 A9","E2 E2 94 80"
DATA "end"

SUB Show (row AS STRING)
    DIM s AS STRING, i AS LONG, c AS LONG
    FOR i = 1 TO LEN(row) STEP 3
        s = s + CHR$(VAL("&H" + MID$(row, i, 2)))
    NEXT
    PRINT row; ":";
    FOR EACH c IN s: PRINT c;: NEXT
    PRINT
END SUB
