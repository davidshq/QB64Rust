' QB 4.5: PAINT with a tile string longer than 64 rows. QB64pe copies the tile into an array of 64 rows
' without checking, and crashed on a 65-byte tile in SCREEN 2. This asks what QB 4.5 does with 64 and 65
' rows in SCREEN 1, 2 and 13, and with 256 and 257 bytes (64 rows and a byte more) in SCREEN 7.
' A row past 64 reads back by POINT at x = 4: row 64 of a longer tile is 0, the rows before it are not.
ON ERROR GOTO h
DIM t AS STRING, i AS INTEGER, m AS INTEGER, n AS INTEGER
OPEN "OUT.TXT" FOR OUTPUT AS #1
FOR m = 1 TO 4
    SELECT CASE m
    CASE 1: SCREEN 1
    CASE 2: SCREEN 2
    CASE 3: SCREEN 13
    CASE 4: SCREEN 7
    END SELECT
    FOR n = 0 TO 1
        IF m = 4 THEN
            ' Four bytes a row: rows 0 to 63 give color 1 (plane 0 set), the 257th byte starts row 64.
            t = ""
            FOR i = 0 TO 63: t = t + CHR$(255) + CHR$(0) + CHR$(0) + CHR$(0): NEXT
            IF n = 1 THEN t = t + CHR$(0)
        ELSE
            ' One byte a row: rows 0 to 63 hold 1 bits, row 64 (the 65th byte) is 0.
            IF m = 1 THEN t = STRING$(64, 85) ELSE IF m = 2 THEN t = STRING$(64, 170) ELSE t = STRING$(64, 3)
            IF n = 1 THEN t = t + CHR$(0)
        END IF
        ' The whole screen is painted; the border color is one the screen does not hold.
        CLS
        PRINT #1, "screen"; m; "len"; LEN(t); ":";
        IF m = 2 THEN PAINT (5, 5), t, 1 ELSE PAINT (5, 5), t, 2
        PRINT #1, " y=1"; POINT(4, 1); " y=64"; POINT(4, 64); " y=65"; POINT(4, 65); " y=129"; POINT(4, 129)
    NEXT
NEXT
SCREEN 0
PRINT #1, "end"
CLOSE #1
SYSTEM
h:
PRINT #1, " [error"; ERR; "]";
RESUME NEXT
