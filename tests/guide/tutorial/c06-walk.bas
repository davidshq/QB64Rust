' Gem Hunt, chapter 6: walk around an empty room with the arrow keys. Esc ends.
OPTION _EXPLICIT
CONST TILE = 32, COLUMNS = 15, ROWS = 11
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
CONST WALL_COLOR = _RGB32(110, 110, 120)
CONST PLAYER_COLOR = _RGB32(255, 210, 0)
DIM row AS INTEGER
DIM col AS INTEGER
DIM k AS STRING

SCREEN _NEWIMAGE(COLUMNS * TILE, ROWS * TILE + TILE, 32)
_TITLE "Gem Hunt"
row = 6
col = 8

DO
    ' Draw the room: a wall along each edge, then the player.
    CLS
    LINE (0, 0)-(COLUMNS * TILE - 1, TILE - 1), WALL_COLOR, BF
    LINE (0, (ROWS - 1) * TILE)-(COLUMNS * TILE - 1, ROWS * TILE - 1), WALL_COLOR, BF
    LINE (0, 0)-(TILE - 1, ROWS * TILE - 1), WALL_COLOR, BF
    LINE ((COLUMNS - 1) * TILE, 0)-(COLUMNS * TILE - 1, ROWS * TILE - 1), WALL_COLOR, BF
    CIRCLE ((col - 1) * TILE + TILE / 2, (row - 1) * TILE + TILE / 2), 12, PLAYER_COLOR
    PAINT ((col - 1) * TILE + TILE / 2, (row - 1) * TILE + TILE / 2), PLAYER_COLOR
    _PRINTSTRING (8, ROWS * TILE + 8), "Arrow keys walk. Esc ends."

    ' Wait for a key, without keeping the computer busy.
    DO
        k = INKEY$
        _LIMIT 30
    LOOP WHILE k = ""

    ' An arrow key gives two characters: CHR$(0), then the key's code.
    IF LEN(k) = 2 THEN
        SELECT CASE ASC(k, 2)
            CASE KEY_UP
                IF row > 2 THEN row = row - 1
            CASE KEY_DOWN
                IF row < ROWS - 1 THEN row = row + 1
            CASE KEY_LEFT
                IF col > 2 THEN col = col - 1
            CASE KEY_RIGHT
                IF col < COLUMNS - 1 THEN col = col + 1
        END SELECT
    END IF
LOOP UNTIL k = CHR$(KEY_ESC)
SYSTEM
