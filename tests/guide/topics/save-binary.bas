$CONSOLE:ONLY
' Saves a game's state as a TYPE in a BINARY file, with a version number first, reads it back, and prints the
' file's bytes, among them the four bytes of a 32-bit color.
CONST SAVE_FILE = "game.sav"
CONST SAVE_VERSION = 1

TYPE SavedGame
    maze AS INTEGER
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
    shade AS _UNSIGNED LONG
END TYPE

DIM game AS SavedGame
DIM back AS SavedGame
DIM version AS LONG
DIM h AS LONG
DIM b AS _UNSIGNED _BYTE
DIM i AS LONG
DIM bytes AS STRING

game.maze = 2
game.row = 5
game.col = 7
game.moves = 41
game.shade = _RGB32(255, 210, 0)

version = SAVE_VERSION
h = FREEFILE
OPEN SAVE_FILE FOR BINARY AS #h
PUT #h, 1, version
PUT #h, , game
CLOSE #h

h = FREEFILE
OPEN SAVE_FILE FOR BINARY AS #h
GET #h, 1, version
GET #h, , back
PRINT "The file holds"; LOF(h); "bytes: 4 for the version and"; LEN(back); "for the game."
PRINT "Version " + _TOSTR$(version) + ", maze " + _TOSTR$(back.maze) + ", row " + _TOSTR$(back.row) + _
    ", column " + _TOSTR$(back.col) + ", moves " + _TOSTR$(back.moves)
PRINT "The color: "; HEX$(back.shade)
' Read the file again, byte by byte.
SEEK #h, 1
FOR i = 1 TO LOF(h)
    GET #h, , b
    bytes = bytes + RIGHT$("0" + HEX$(b), 2) + " "
NEXT
CLOSE #h
PRINT "Its bytes: "; bytes
' The color is the last four bytes, 13 to 16.
PRINT "The color's four bytes: "; MID$(bytes, 12 * 3 + 1, 11); ", that is blue, green, red, alpha"
SYSTEM
