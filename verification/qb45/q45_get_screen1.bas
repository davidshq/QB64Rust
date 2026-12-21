' QB 4.5: graphics GET in SCREEN 1 (2 bits per pixel) of rows whose width is no multiple of 4, and into an
' array too small. QB64pe stores a byte left by an earlier GET at the end of such a row, and checks the array's
' size for half the bytes it writes. The same steps as verification\v90_a5_get_screen1.
ON ERROR GOTO h
DIM w AS INTEGER, x AS INTEGER, y AS INTEGER
DIM s(20) AS INTEGER, c(3) AS INTEGER, d(2) AS INTEGER
OPEN "OUT.TXT" FOR OUTPUT AS #1
' A GET in SCREEN 2 whose last byte is partly filled: 3 pixels set give &HE0.
SCREEN 2
PSET (0, 0), 1: PSET (1, 0), 1: PSET (2, 0), 1
GET (0, 0)-(2, 0), s
PRINT #1, "screen 2, width 3: "; HEX$(s(0)); " "; HEX$(s(1)); " "; HEX$(s(2))

SCREEN 1
FOR y = 0 TO 1
    FOR x = 0 TO 15
        PSET (x, y), (x + y) MOD 3 + 1
    NEXT
NEXT
FOR w = 1 TO 9
    ERASE s
    GET (0, 0)-(w - 1, 1), s
    PRINT #1, "width"; w; ": ";
    FOR x = 0 TO 5: PRINT #1, HEX$(s(x)); " ";: NEXT
    PUT (0, 50), s, PSET
    PRINT #1, "put back:";
    FOR x = 0 TO w - 1: PRINT #1, POINT(x, 50);: NEXT
    PRINT #1, "/";
    FOR x = 0 TO w - 1: PRINT #1, POINT(x, 51);: NEXT
    PRINT #1, ""
NEXT

' 16 pixels take 4 bytes after the 4 of the size: 8 bytes, which c has and d, of 6 bytes, has not.
PRINT #1, "array of 8 bytes:";
GET (0, 0)-(15, 0), c
PRINT #1, " "; HEX$(c(0)); " "; HEX$(c(1)); " "; HEX$(c(2)); " "; HEX$(c(3))
PRINT #1, "array of 6 bytes:";
GET (0, 0)-(15, 0), d
PRINT #1, " "; HEX$(d(0)); " "; HEX$(d(1)); " "; HEX$(d(2))
SCREEN 0
PRINT #1, "end"
CLOSE #1
SYSTEM
h:
PRINT #1, " [error"; ERR; "]";
RESUME NEXT
