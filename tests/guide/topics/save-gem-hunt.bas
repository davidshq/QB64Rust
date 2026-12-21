' Gem Hunt that saves: S saves the maze being played, and the title screen offers to go on with a saved game.
CONST TILE = 32, COLUMNS = 15, ROWS = 11, MAZES = 3
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
CONST BEST_FILE = "gemhunt.txt"
CONST SAVE_FILE = "gemhunt.sav"
CONST SAVE_VERSION = 1

' The tiles of tiles.png, from left to right: each member's value is its place in the sheet.
ENUM Sprite
    Floor
    Wall
    Gem
    Door
    Open
    Player
END ENUM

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

' What a save file holds after its version number: the maze, the player, and every tile, row by row.
TYPE SavedGame
    maze AS INTEGER
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
    gemsLeft AS INTEGER
    tiles AS STRING * 165
END TYPE

DIM SHARED tile(1 TO ROWS, 1 TO COLUMNS) AS STRING
DIM SHARED player AS PlayerState
DIM SHARED gemsLeft AS INTEGER
DIM SHARED best(1 TO MAZES) AS INTEGER
DIM SHARED sheet AS LONG
DIM SHARED maze AS INTEGER
DIM saved AS SavedGame
DIM haveSave AS LONG
DIM goOn AS LONG
DIM gaveUp AS INTEGER
DIM k AS STRING

SCREEN _NEWIMAGE(COLUMNS * TILE, ROWS * TILE + TILE, 32)
_TITLE "Gem Hunt"
sheet = _LOADIMAGE("tiles.png", 32)
IF sheet >= -1 THEN
    PRINT "Cannot load tiles.png"
    END
END IF
LoadBest()

DO
    ' The title screen.
    haveSave = LoadGame(BYREF saved)
    CLS
    _PRINTSTRING (40, 48), "G E M   H U N T"
    _PRINTSTRING (40, 88), "Collect every gem, then leave by the door."
    _PRINTSTRING (40, 108), "Arrow keys walk. S saves. Esc gives up."
    ShowBest(148)
    IF haveSave THEN
        _PRINTSTRING (40, 228), "C goes on with the game saved in maze " + _TOSTR$(saved.maze) + "."
    END IF
    _PRINTSTRING (40, 248), "Press a key to start."
    k = UCASE$(WaitForKey$)
    goOn = haveSave AND k = "C"

    ' Play the mazes in order, until the last one is done or the player gives up.
    maze = 1
    IF goOn THEN maze = saved.maze
    gaveUp = 0
    DO WHILE maze <= MAZES AND gaveUp = 0
        IF goOn THEN
            RestoreGame(saved)
            goOn = 0
        ELSE
            LoadMaze(maze)
        END IF
        IF PlayMaze THEN
            IF best(maze) = 0 OR player.moves < best(maze) THEN best(maze) = player.moves
            maze = maze + 1
        ELSE
            gaveUp = -1
        END IF
    LOOP
    SaveBest()

    ' The end of a game.
    CLS
    IF gaveUp THEN
        _PRINTSTRING (40, 48), "You gave up in maze " + _TOSTR$(maze) + "."
    ELSE
        _PRINTSTRING (40, 48), "You found every gem in every maze!"
    END IF
    ShowBest(88)
    _PRINTSTRING (40, 188), "Play again? (Y/N)"
    DO
        k = UCASE$(WaitForKey$)
    LOOP UNTIL k = "Y" OR k = "N"
LOOP UNTIL k = "N"
_FREEIMAGE sheet
SYSTEM

Maze1:
DATA "###############"
DATA "#P....#.......#"
DATA "#.###.#.#####.#"
DATA "#.#*..#.#...#.#"
DATA "#.#####.#.#.#.#"
DATA "#.......#.#*..#"
DATA "#####.###.#####"
DATA "#*..#.....#...#"
DATA "#.#.#####.#.#D#"
DATA "#.#...*.....#.#"
DATA "###############"
Maze2:
DATA "###############"
DATA "#P..#....*....#"
DATA "#.#.#.#####.#.#"
DATA "#.#...#...#.#.#"
DATA "#.#####.#.#.#.#"
DATA "#*......#...#*#"
DATA "#######.#####.#"
DATA "#.....#.....#.#"
DATA "#.###.#####.#.#"
DATA "#*..#.......#D#"
DATA "###############"
Maze3:
DATA "###############"
DATA "#.....*.......#"
DATA "#.#####.#####.#"
DATA "#.#...#.#...#.#"
DATA "#.#.#.#.#.#.#.#"
DATA "#P..#*..#.#*..#"
DATA "#####.###.#####"
DATA "#D....#...#...#"
DATA "#####.#.#.#.#.#"
DATA "#*......#...#*#"
DATA "###############"

' Plays one maze. Gives true when the player leaves by the door, and false when they give up with Esc.
FUNCTION PlayMaze RETURNS INTEGER
    DIM k AS STRING
    DIM status AS STRING
    DO
        DrawMaze()
        _PRINTSTRING (8, ROWS * TILE + 8), "Gems left: " + _TOSTR$(gemsLeft) + "   Moves: " + _TOSTR$(player.moves) + status
        k = WaitForKey$
        status = ""
        IF k = CHR$(KEY_ESC) THEN EXIT FUNCTION
        IF UCASE$(k) = "S" THEN
            SaveGame()
            status = "   Saved."
        END IF
        IF ASC(k) = 0 THEN
            SELECT CASE ASC(k, 2)
                CASE KEY_UP
                    MovePlayer(Direction.Up)
                CASE KEY_DOWN
                    MovePlayer(Direction.Down)
                CASE KEY_LEFT
                    MovePlayer(Direction.Left)
                CASE KEY_RIGHT
                    MovePlayer(Direction.Right)
            END SELECT
        END IF
    LOOP UNTIL tile(player.row, player.col) = "D"
    DrawMaze()
    _PRINTSTRING (8, ROWS * TILE + 8), "Out in " + _TOSTR$(player.moves) + " moves! Press a key."
    k = WaitForKey$
    PlayMaze = -1
END FUNCTION

' Writes the version number, then the maze being played, to the save file.
SUB SaveGame
    DIM game AS SavedGame
    DIM version AS LONG
    DIM h AS LONG
    DIM r AS INTEGER
    DIM c AS INTEGER
    DIM all AS STRING
    game.maze = maze
    game.row = player.row
    game.col = player.col
    game.moves = player.moves
    game.gemsLeft = gemsLeft
    FOR r = 1 TO ROWS
        FOR c = 1 TO COLUMNS
            all = all + tile(r, c)
        NEXT
    NEXT
    game.tiles = all
    version = SAVE_VERSION
    IF _FILEEXISTS(SAVE_FILE) THEN KILL SAVE_FILE
    h = FREEFILE
    OPEN SAVE_FILE FOR BINARY AS #h
    PUT #h, 1, version
    PUT #h, , game
    CLOSE #h
END SUB

' Reads the save file into game. Gives true when it did, and false when the file is missing, too short, or of
' another version.
FUNCTION LoadGame (BYREF game AS SavedGame) RETURNS LONG
    DIM h AS LONG
    DIM version AS LONG
    IF NOT _FILEEXISTS(SAVE_FILE) THEN EXIT FUNCTION
    h = FREEFILE
    OPEN SAVE_FILE FOR BINARY AS #h
    IF LOF(h) <> LEN(version) + LEN(game) THEN
        CLOSE #h
        EXIT FUNCTION
    END IF
    GET #h, 1, version
    IF version <> SAVE_VERSION THEN
        CLOSE #h
        EXIT FUNCTION
    END IF
    GET #h, , game
    CLOSE #h
    LoadGame = -1
END FUNCTION

' Puts the saved maze back as it was saved: its tiles, the player and the count of moves.
SUB RestoreGame (game AS SavedGame)
    DIM r AS INTEGER
    DIM c AS INTEGER
    FOR r = 1 TO ROWS
        FOR c = 1 TO COLUMNS
            tile(r, c) = MID$(game.tiles, (r - 1) * COLUMNS + c, 1)
        NEXT
    NEXT
    player.row = game.row
    player.col = game.col
    player.moves = game.moves
    gemsLeft = game.gemsLeft
END SUB

' Reads maze number n from its DATA lines, finds where the player starts, and counts the gems.
SUB LoadMaze (n AS INTEGER)
    DIM mapLine AS STRING
    DIM r AS INTEGER
    DIM c AS INTEGER
    SELECT CASE n
        CASE 1
            RESTORE Maze1
        CASE 2
            RESTORE Maze2
        CASE 3
            RESTORE Maze3
    END SELECT
    gemsLeft = 0
    player.moves = 0
    FOR r = 1 TO ROWS
        READ mapLine
        FOR c = 1 TO COLUMNS
            tile(r, c) = MID$(mapLine, c, 1)
            IF tile(r, c) = "P" THEN
                player.row = r
                player.col = c
                tile(r, c) = "."
            END IF
            IF tile(r, c) = "*" THEN gemsLeft = gemsLeft + 1
        NEXT
    NEXT
END SUB

' Reads the best counts from the file, if there is one. A count of 0 means the maze has not been finished yet.
SUB LoadBest
    DIM f AS INTEGER
    DIM n AS INTEGER
    IF _FILEEXISTS(BEST_FILE) THEN
        f = FREEFILE
        OPEN BEST_FILE FOR INPUT AS #f
        FOR n = 1 TO MAZES
            INPUT #f, best(n)
        NEXT
        CLOSE #f
    END IF
END SUB

' Writes the best counts to the file, one a line.
SUB SaveBest
    DIM f AS INTEGER
    DIM n AS INTEGER
    f = FREEFILE
    OPEN BEST_FILE FOR OUTPUT AS #f
    FOR n = 1 TO MAZES
        PRINT #f, best(n)
    NEXT
    CLOSE #f
END SUB

' Lists the best count of each maze, starting at pixel row y.
SUB ShowBest (y AS INTEGER)
    DIM n AS INTEGER
    DIM text AS STRING
    FOR n = 1 TO MAZES
        IF best(n) = 0 THEN
            text = "not finished yet"
        ELSE
            text = _TOSTR$(best(n)) + " moves"
        END IF
        _PRINTSTRING (40, y + (n - 1) * 20), "Maze " + _TOSTR$(n) + ", best: " + text
    NEXT
END SUB

' Draws every tile, then the player over the floor.
SUB DrawMaze
    DIM r AS INTEGER
    DIM c AS INTEGER
    CLS
    FOR r = 1 TO ROWS
        FOR c = 1 TO COLUMNS
            DrawTile(r, c)
        NEXT
    NEXT
    DrawSprite(Sprite.Player, player.row, player.col)
END SUB

' Draws the tile at row r, column c. The door is shut until every gem is found.
SUB DrawTile (r AS INTEGER, c AS INTEGER)
    SELECT CASE tile(r, c)
        CASE "#"
            DrawSprite(Sprite.Wall, r, c)
        CASE "*"
            DrawSprite(Sprite.Gem, r, c)
        CASE "D"
            IF gemsLeft = 0 THEN DrawSprite(Sprite.Open, r, c) ELSE DrawSprite(Sprite.Door, r, c)
        CASE ELSE
            DrawSprite(Sprite.Floor, r, c)
    END SELECT
END SUB

' Draws sprite s of the sheet on the tile at row r, column c. Sprite s starts at x = s * TILE in the sheet.
SUB DrawSprite (s AS Sprite, r AS INTEGER, c AS INTEGER)
    DIM x AS LONG
    DIM y AS LONG
    DIM sx AS LONG
    x = (c - 1) * TILE
    y = (r - 1) * TILE
    sx = CLNG(s) * TILE
    _PUTIMAGE (x, y), sheet, , (sx, 0)-(sx + TILE - 1, TILE - 1)
END SUB

' Waits for a key, and gives it.
FUNCTION WaitForKey$
    DIM k AS STRING
    DO
        k = INKEY$
        _LIMIT 30
    LOOP WHILE k = ""
    WaitForKey$ = k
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
SUB MovePlayer (way AS Direction)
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
