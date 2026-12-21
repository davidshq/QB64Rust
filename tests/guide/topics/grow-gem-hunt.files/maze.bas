' Gem Hunt's mazes, and the rules of walking in them. Nothing here draws or reads a key.
MODULE Maze
EXPORT COLUMNS, ROWS, MAZES, Direction, PlayerState, player, gemsLeft, Load, TileAt, CanWalk, Move

CONST COLUMNS = 15, ROWS = 11, MAZES = 3

' The four ways the player can walk.
ENUM Direction
    Up
    Down
    Left
    Right
END ENUM

TYPE PlayerState
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
END TYPE

DIM SHARED player AS PlayerState
DIM SHARED gemsLeft AS INTEGER
DIM SHARED tile(1 TO ROWS, 1 TO COLUMNS) AS STRING
DIM SHARED plans AS LIST OF LIST OF STRING

' The plans of the three mazes, one string a row: # a wall, * a gem, D the door, P where the player starts.
plans.Add(["###############", _
           "#P....#.......#", _
           "#.###.#.#####.#", _
           "#.#*..#.#...#.#", _
           "#.#####.#.#.#.#", _
           "#.......#.#*..#", _
           "#####.###.#####", _
           "#*..#.....#...#", _
           "#.#.#####.#.#D#", _
           "#.#...*.....#.#", _
           "###############"])
plans.Add(["###############", _
           "#P..#....*....#", _
           "#.#.#.#####.#.#", _
           "#.#...#...#.#.#", _
           "#.#####.#.#.#.#", _
           "#*......#...#*#", _
           "#######.#####.#", _
           "#.....#.....#.#", _
           "#.###.#####.#.#", _
           "#*..#.......#D#", _
           "###############"])
plans.Add(["###############", _
           "#.....*.......#", _
           "#.#####.#####.#", _
           "#.#...#.#...#.#", _
           "#.#.#.#.#.#.#.#", _
           "#P..#*..#.#*..#", _
           "#####.###.#####", _
           "#D....#...#...#", _
           "#####.#.#.#.#.#", _
           "#*......#...#*#", _
           "###############"])

' Sets up maze number n from its plan: finds where the player starts, and counts the gems.
SUB Load (n AS INTEGER)
    DIM r AS INTEGER
    DIM c AS INTEGER
    gemsLeft = 0
    player.moves = 0
    FOR r = 1 TO ROWS
        FOR c = 1 TO COLUMNS
            tile(r, c) = MID$(plans[n - 1][r - 1], c, 1)
            IF tile(r, c) = "P" THEN
                player.row = r
                player.col = c
                tile(r, c) = "."
            END IF
            IF tile(r, c) = "*" THEN gemsLeft = gemsLeft + 1
        NEXT
    NEXT
END SUB

' The tile at row r, column c: "#", "*", "D" or ".".
FUNCTION TileAt$ (r AS INTEGER, c AS INTEGER)
    TileAt$ = tile(r, c)
END FUNCTION

' True when the player may walk onto the tile at row r, column c: not a wall, and not the door while it is shut.
FUNCTION CanWalk (r AS INTEGER, c AS INTEGER) RETURNS INTEGER
    SELECT CASE tile(r, c)
        CASE "#"
            CanWalk = 0
        CASE "D"
            CanWalk = (gemsLeft = 0)
        CASE ELSE
            CanWalk = -1
    END SELECT
END FUNCTION

' Moves the player one tile the way given, counts the move, and picks up a gem the player steps on.
SUB Move (way AS Direction)
    DIM r AS INTEGER
    DIM c AS INTEGER
    r = player.row
    c = player.col
    SELECT CASE way
        CASE Direction.Up
            r = r - 1
        CASE Direction.Down
            r = r + 1
        CASE Direction.Left
            c = c - 1
        CASE Direction.Right
            c = c + 1
    END SELECT
    IF CanWalk(r, c) THEN
        player.row = r
        player.col = c
        player.moves = player.moves + 1
        IF tile(r, c) = "*" THEN
            tile(r, c) = "."
            gemsLeft = gemsLeft - 1
        END IF
    END IF
END SUB
