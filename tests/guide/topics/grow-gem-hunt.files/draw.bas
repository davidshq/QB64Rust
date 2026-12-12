' Drawing Gem Hunt's maze, from what the module Maze holds.
MODULE Draw
IMPORT Maze
EXPORT TILE, Board

CONST TILE = 32
CONST WALL_COLOR = _RGB32(110, 110, 120)
CONST GEM_COLOR = _RGB32(0, 220, 120)
CONST DOOR_COLOR = _RGB32(150, 90, 40)
CONST PLAYER_COLOR = _RGB32(255, 210, 0)

' Draws every tile and the player.
SUB Board
    DIM r AS INTEGER
    DIM c AS INTEGER
    CLS
    FOR r = 1 TO Maze.ROWS
        FOR c = 1 TO Maze.COLUMNS
            DrawTile(r, c)
        NEXT
    NEXT
    DrawCircle(Maze.player.row, Maze.player.col, 12, PLAYER_COLOR)
END SUB

' Draws the tile at row r, column c. The door is a filled box while it is shut, and only its frame once it is open.
SUB DrawTile (r AS INTEGER, c AS INTEGER)
    DIM x AS INTEGER
    DIM y AS INTEGER
    x = (c - 1) * TILE
    y = (r - 1) * TILE
    SELECT CASE Maze.TileAt$(r, c)
        CASE "#"
            LINE (x, y)-(x + TILE - 1, y + TILE - 1), WALL_COLOR, BF
        CASE "*"
            DrawCircle(r, c, 8, GEM_COLOR)
        CASE "D"
            IF Maze.gemsLeft = 0 THEN
                LINE (x + 4, y)-(x + TILE - 5, y + TILE - 1), DOOR_COLOR, B
            ELSE
                LINE (x + 4, y)-(x + TILE - 5, y + TILE - 1), DOOR_COLOR, BF
            END IF
    END SELECT
END SUB

' Draws a filled circle in the middle of the tile at row r, column c.
SUB DrawCircle (r AS INTEGER, c AS INTEGER, radius AS INTEGER, shade AS _UNSIGNED LONG)
    DIM x AS INTEGER
    DIM y AS INTEGER
    x = (c - 1) * TILE + TILE / 2
    y = (r - 1) * TILE + TILE / 2
    CIRCLE (x, y), radius, shade
    PAINT (x, y), shade
END SUB
