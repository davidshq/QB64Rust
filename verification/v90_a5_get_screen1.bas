$CONSOLE:ONLY
' Graphics GET in SCREEN 1 (2 bits per pixel) of rows whose width is no multiple of 4 (DIVERGENCES-QB64PE.md
' D-104), and into an array too small (D-105). QB64pe stores a byte left by an earlier GET at the end of such a
' row, here &HE0 from the SCREEN 2 image, and checks the array's size for half the bytes it writes. QB64Rust
' stores the row's last pixels, as QB 4.5 does (verification\qb45\q45_get_screen1), and raises error 5. The GET
' into the array of 6 bytes writes 8 in QB64pe, which stays inside the heap block's rounding.
ON ERROR GOTO handler
DIM w AS INTEGER, x AS INTEGER, y AS INTEGER, img2 AS LONG, img1 AS LONG, e AS INTEGER
DIM s(20) AS INTEGER, c(3) AS INTEGER, d(2) AS INTEGER
DIM t AS STRING
' A GET in SCREEN 2 whose last byte is partly filled: 3 pixels set give &HE0.
img2 = _NEWIMAGE(640, 200, 2)
_DEST img2: _SOURCE img2
PSET (0, 0), 1: PSET (1, 0), 1: PSET (2, 0), 1
GET (0, 0)-(2, 0), s()
_DEST _CONSOLE
PRINT "screen 2, width 3: "; HEX$(s(0)); " "; HEX$(s(1)); " "; HEX$(s(2))

img1 = _NEWIMAGE(320, 200, 1)
_DEST img1: _SOURCE img1
FOR y = 0 TO 1
    FOR x = 0 TO 15
        PSET (x, y), (x + y) MOD 3 + 1
    NEXT
NEXT
FOR w = 1 TO 9
    ERASE s
    GET (0, 0)-(w - 1, 1), s()
    t = "width" + STR$(w) + " : "
    FOR x = 0 TO 5: t = t + HEX$(s(x)) + " ": NEXT
    PUT (0, 50), s(), PSET
    t = t + "put back:"
    FOR x = 0 TO w - 1: t = t + STR$(POINT(x, 50)): NEXT
    t = t + " /"
    FOR x = 0 TO w - 1: t = t + STR$(POINT(x, 51)): NEXT
    _DEST _CONSOLE: PRINT t: _DEST img1
NEXT

' 16 pixels take 4 bytes after the 4 of the size: 8 bytes, which c has and d, of 6 bytes, has not.
e = 0: GET (0, 0)-(15, 0), c()
_DEST _CONSOLE
PRINT "array of 8 bytes: error"; e; HEX$(c(0)); " "; HEX$(c(1)); " "; HEX$(c(2)); " "; HEX$(c(3))
e = 0: GET (0, 0)-(15, 0), d()
PRINT "array of 6 bytes: error"; e; HEX$(d(0)); " "; HEX$(d(1)); " "; HEX$(d(2))
SYSTEM

handler:
e = ERR
RESUME NEXT
