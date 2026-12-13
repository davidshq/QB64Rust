' Draws tiles from one picture file that holds several of them side by side: a sheet of tiles.
CONST TILE = 32
DIM sheet AS LONG
DIM n AS LONG

SCREEN _NEWIMAGE(320, 160, 32)
sheet = _LOADIMAGE("tiles.png", 32)
IF sheet >= -1 THEN
    PRINT "Cannot load tiles.png"
    END
END IF

_PRINTSTRING (8, 8), "The sheet, as it is in the file:"
_PUTIMAGE (8, 28), sheet
_PRINTSTRING (8, 76), "Tile 2 (the gem), three times:"
FOR n = 0 TO 2
    DrawTile(sheet, 2, 8 + n * 40, 96)
NEXT
DrawTile(sheet, 5, 128, 96)
_FREEIMAGE sheet
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM

' Draws tile number n of the sheet with its top left corner at (x, y). Tile n starts at x = n * TILE in the sheet.
SUB DrawTile (sheet AS LONG, n AS LONG, x AS LONG, y AS LONG)
    _PUTIMAGE (x, y), sheet, , (n * TILE, 0)-(n * TILE + TILE - 1, TILE - 1)
END SUB
