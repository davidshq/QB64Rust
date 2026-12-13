$STRINGS:UTF8
$EXTENSIONS:MODULES
$CONSOLE
$SCREENHIDE
' Verification (2026-12-09): libqb's decoder of UTF-8 reads bytes as the module Text does (OpenSpec change
' utf8-screen, design D2). Each row of the table of v88_c4_invalid_bytes is printed on the text screen. The line
' gives the bytes in hex, the cursor's move, the cells read back with SCREEN(row, column), and whether the move is
' Text.Count and the cells are Text.Utf8ToCp437$ of the same bytes. QB64pe rejects the first line; this program is
' judged by its output in tests\verification\diverged\.
IMPORT Text
SCREEN 0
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
' Characters of code page 437: an accent, a box line, a symbol and the replacement character.
DATA "C3 A9","E2 94 80","E2 98 BA","EF BF BD"
DATA "end"

SUB Show (row AS STRING)
    DIM s AS STRING, i AS LONG, moved AS LONG, cells AS STRING, want AS STRING, same AS LONG
    FOR i = 1 TO LEN(row) STEP 3
        s = s + CHR$(VAL("&H" + MID$(row, i, 2)))
    NEXT
    _DEST 0
    CLS
    LOCATE 1, 1: PRINT s;
    moved = POS(0) - 1
    FOR i = 1 TO moved
        cells = cells + STR$(SCREEN(1, i))
    NEXT
    want = Text.Utf8ToCp437$(s)
    same = moved = Text.Count(s) AND moved = LEN(want)
    FOR i = 1 TO moved
        IF same THEN same = SCREEN(1, i) = ASC(want, i)
    NEXT
    _DEST _CONSOLE
    PRINT row; ":"; moved; "|"; cells; " |";
    IF same THEN PRINT " same" ELSE PRINT " differs"
END SUB
