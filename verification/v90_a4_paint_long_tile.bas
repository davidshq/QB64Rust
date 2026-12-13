$CONSOLE:ONLY
' PAINT with a tile of more than 64 rows (DIVERGENCES-QB64PE.md D-098). QB64pe keeps the tile in an array of 8
' columns of 64 rows, so row 64 of a column lands on row 0 of the next. In SCREEN 13 a tile is one column wide and
' all 200 rows come out right in both compilers. In SCREEN 1 a tile is 4 columns wide: QB64pe paints row 64 of
' columns 0 to 2 with row 0's color of the next column (1 1 1 3), QB64Rust with row 64's own (3 3 3 3). In
' SCREEN 2 and 7 to 12 such a tile writes past QB64pe's array; that is not run here.
DIM t AS STRING, r AS INTEGER, img AS LONG
img = _NEWIMAGE(320, 210, 13)
_DEST img: _SOURCE img
t = ""
FOR r = 0 TO 199: t = t + CHR$(r + 1): NEXT
PAINT (5, 5), t, 255
_DEST _CONSOLE
PRINT "SCREEN 13, 200 rows: rows 0, 64, 150, 199, 200:"; POINT(0, 0); POINT(0, 64); POINT(0, 150); POINT(0, 199); POINT(0, 200)
_FREEIMAGE img

img = _NEWIMAGE(320, 200, 1)
_DEST img: _SOURCE img
t = STRING$(64, &H55) + CHR$(&HFF)
PAINT (5, 5), t, 2
_DEST _CONSOLE
PRINT "SCREEN 1, 65 rows: row 0, x 0 to 3:"; POINT(0, 0); POINT(1, 0); POINT(2, 0); POINT(3, 0)
PRINT "SCREEN 1, 65 rows: row 64, x 0 to 3:"; POINT(0, 64); POINT(1, 64); POINT(2, 64); POINT(3, 64)
PRINT "SCREEN 1, 65 rows: row 65, x 0 to 3:"; POINT(0, 65); POINT(1, 65); POINT(2, 65); POINT(3, 65)
_FREEIMAGE img
SYSTEM
