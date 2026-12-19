# Saving and loading data

This guide keeps a game's data in files between runs: its settings, a saved game, and a table of best scores. It
checks a file before trusting it, and ends with Gem Hunt saving a maze and going on with it later. You should know
how to open, write and read a text file ([chapter 10 of the tutorial](../tutorial/10-levels-and-a-best-score.md),
and the recipes [Write lines to a file](../cookbook/write-lines.md) and
[Read a whole file](../cookbook/read-a-whole-file.md)).

The programs are written for the edition `next`, as a new project is: each variable is declared, a `SUB` is called
with its arguments in parentheses, and lists and maps need no `$EXTENSIONS` line
([Editions](../../reference/chapters/editions.md)).

Which kind of file to use:

| To keep | Open it | Why |
|---|---|---|
| Settings a person may read or edit | `FOR INPUT` and `FOR OUTPUT`, as text | One line each, in words; a line can be added or lost without harm |
| A game's whole state | `FOR BINARY`, with `PUT` and `GET` of a `TYPE` | The bytes of the variables, written and read in one statement |
| A table of records of one size | `FOR RANDOM`, with `LEN =` the record's size | Record n is read or changed by its number, in place |

## Settings in a text file

A settings file holds one `name=value` line for each setting. The program starts from its defaults, then takes each
line of the file it knows. A setting the file lacks keeps its default, and so does every setting when there is no
file at all. The settings are kept in a map, which finds a value by its name
([Lists and maps](../../reference/chapters/collections.md)). A SUB gets a copy of each argument, so `Defaults` and
`LoadSettings` take the map with `BYREF`, in the header and at each call, to fill the caller's map
([Procedures](../../reference/chapters/procedures.md#copied-arguments-and-byref)):

<!-- begin generated: topic:save-settings -->
```qb64
' Keeps a game's settings in a text file of name=value lines, read into a map. A setting the file does not have,
' and every setting when there is no file, keeps its default.
DIM settings AS MAP OF STRING TO STRING

Defaults(BYREF settings)
LoadSettings(BYREF settings, "missing.txt")
PRINT "With no file:"
ShowSettings(settings)

Defaults(BYREF settings)
LoadSettings(BYREF settings, "settings.txt")
PRINT "From settings.txt:"
ShowSettings(settings)

settings["volume"] = "5"
SaveSettings(settings, "settings.txt")
Defaults(BYREF settings)
LoadSettings(BYREF settings, "settings.txt")
PRINT "After the volume was changed to 5 and saved:"
ShowSettings(settings)
SYSTEM

' Sets every setting to its default.
SUB Defaults (BYREF settings AS MAP OF STRING TO STRING)
    settings.Clear()
    settings["volume"] = "8"
    settings["fullscreen"] = "no"
    settings["name"] = "Player"
END SUB

' Reads the settings in file f, if it is there. A line is name=value; spaces around either are dropped. A line
' without =, a line that starts with #, and a name the game does not know are skipped.
SUB LoadSettings (BYREF settings AS MAP OF STRING TO STRING, f AS STRING)
    DIM h AS LONG
    DIM text AS STRING
    DIM equals AS LONG
    DIM setting AS STRING
    IF NOT _FILEEXISTS(f) THEN EXIT SUB
    h = FREEFILE
    OPEN f FOR INPUT AS #h
    DO UNTIL EOF(h)
        LINE INPUT #h, text
        equals = INSTR(text, "=")
        IF equals > 0 AND LEFT$(LTRIM$(text), 1) <> "#" THEN
            setting = LCASE$(_TRIM$(LEFT$(text, equals - 1)))
            IF settings.Has(setting) THEN settings[setting] = _TRIM$(MID$(text, equals + 1))
        END IF
    LOOP
    CLOSE #h
END SUB

' Writes every setting to file f, one name=value line each, in the order of the map.
SUB SaveSettings (settings AS MAP OF STRING TO STRING, f AS STRING)
    DIM h AS LONG
    DIM names AS LIST OF STRING
    DIM i AS LONG
    names = settings.Keys
    h = FREEFILE
    OPEN f FOR OUTPUT AS #h
    FOR i = 0 TO names.Count - 1
        PRINT #h, names[i]; "="; settings[names[i]]
    NEXT
    CLOSE #h
END SUB

' Prints every setting.
SUB ShowSettings (settings AS MAP OF STRING TO STRING)
    DIM names AS LIST OF STRING
    DIM i AS LONG
    names = settings.Keys
    FOR i = 0 TO names.Count - 1
        PRINT "  "; names[i]; " = "; settings[names[i]]
    NEXT
END SUB
```

Output:

```text
With no file:
  volume = 8
  fullscreen = no
  name = Player
From settings.txt:
  volume = 3
  fullscreen = no
  name = Ann
After the volume was changed to 5 and saved:
  volume = 5
  fullscreen = no
  name = Ann
```
<!-- end generated -->

The file has a comment, a setting in another spelling than the game's (`colour`), and a line with no `=`. The
program skips all three. It writes `name = Ann` back as `name=Ann`, since it drops the spaces around both sides.
`settings.Keys` gives the names in the order they were first added, so the file is always written in the same
order.

## A saved game in a binary file

A file opened `FOR BINARY` holds bytes, and `PUT` writes a variable's bytes into it: all the members of a `TYPE` in
one statement. `GET` reads them back the same way ([`PUT`](../../reference/entries/put.md),
[`GET`](../../reference/entries/get.md)). Put a version number first. A later version of the game can then tell an
old file from its own:

```qb64
OPEN SAVE_FILE FOR BINARY AS #h
PUT #h, 1, version
PUT #h, , game
CLOSE #h
```

The position 1 is the first byte; a position left out goes on from where the last `PUT` or `GET` ended.

<!-- begin generated: topic:save-binary -->
```qb64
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
```

Output:

```text
The file holds 16 bytes: 4 for the version and 12 for the game.
Version 1, maze 2, row 5, column 7, moves 41
The color: FFFFD200
Its bytes: 01 00 00 00 02 00 05 00 07 00 29 00 00 D2 FF FF 
The color's four bytes: 00 D2 FF FF, that is blue, green, red, alpha
```
<!-- end generated -->

The 16 bytes are the version, 4 bytes, then the five members, 2 bytes for each `INTEGER` and 4 for the
`_UNSIGNED LONG`. Each number's bytes come lowest first: 41 moves is `29 00`.

**Tip.** A 32-bit color in a file is four bytes in the order blue, green, red, alpha, not the order `HEX$` prints.
`_RGB32(255, 210, 0)` is `FFFFD200` to `HEX$`, and `00 D2 FF FF` in the file. Keep that in mind when another program
reads the file.
<!-- src: tests\guide\topics\save-binary; docs\reference\entries\put.md -->

## Best scores in a random file

A file opened `FOR RANDOM` is a row of records of one size, given by `LEN =` when it is opened. `PUT #h, n, entry`
writes record n, and `GET #h, n, entry` reads it, so one record can be changed without the others being read or
written again ([Record files](../../reference/chapters/record-files.md)):

```qb64
GET #h, 3, entry
PRINT "Record 3 was: "; RTRIM$(entry.player); entry.moves
entry.moves = 79
PUT #h, 3, entry
```

A record must have a size that does not change, so the name is a `STRING * 8`, which always holds 8 characters.

<!-- begin generated: topic:save-records -->
```qb64
' Keeps the best scores in a RANDOM file of records of one size: record n is read or written by its number, and
' changed in place. Then every record is read into a list.
CONST SCORES_FILE = "scores.dat"

TYPE Score
    player AS STRING * 8
    moves AS INTEGER
END TYPE

DIM entry AS Score
DIM scores AS LIST OF Score
DIM h AS LONG
DIM n AS LONG

' Write four records.
h = FREEFILE
OPEN SCORES_FILE FOR RANDOM AS #h LEN = LEN(entry)
AddScore(h, 1, "Ann", 88)
AddScore(h, 2, "Bob", 95)
AddScore(h, 3, "Cy", 120)
AddScore(h, 4, "Dee", 101)
PRINT "The file holds"; LOF(h) \ LEN(entry); "records of"; LEN(entry); "bytes."

' Cy plays again and does better: read record 3, change it, write it back in the same place.
GET #h, 3, entry
PRINT "Record 3 was: "; RTRIM$(entry.player); entry.moves
entry.moves = 79
PUT #h, 3, entry

' Read every record into a list.
FOR n = 1 TO LOF(h) \ LEN(entry)
    GET #h, n, entry
    scores.Add(entry)
NEXT
CLOSE #h
PRINT "The list holds"; scores.Count; "scores:"
FOR n = 0 TO scores.Count - 1
    PRINT "  "; scores[n].player; scores[n].moves
NEXT
SYSTEM

' Writes record n of the open file h: who and in how many moves.
SUB AddScore (h AS LONG, n AS LONG, who AS STRING, moves AS INTEGER)
    DIM entry AS Score
    entry.player = who
    entry.moves = moves
    PUT #h, n, entry
END SUB
```

Output:

```text
The file holds 4 records of 10 bytes.
Record 3 was: Cy 120 
The list holds 4 scores:
  Ann      88 
  Bob      95 
  Cy       79 
  Dee      101 
```
<!-- end generated -->

`LOF` gives the file's size in bytes, so `LOF(h) \ LEN(entry)` is the number of records. The program reads them all
into a list, `LIST OF Score`, which grows with each `Add`.

## A file that is damaged or old

A save file can be cut short when the game stops while it writes, and a file from another version of the game has
other members. Reading either one gives a game in a state that never was. So check the file before you read the
game from it: its length must be the length of what it holds, and its version number this version's.

<!-- begin generated: topic:save-damaged -->
```qb64
' Loads a saved game only when the file is whole and of this version of the game: its length and its version
' number are checked before the game is read. Otherwise the game starts fresh.
CONST SAVE_VERSION = 1

TYPE SavedGame
    maze AS INTEGER
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
    shade AS _UNSIGNED LONG
END TYPE

DIM game AS SavedGame

' Three files to load: a good one, one cut short, and one from a later version of the game.
game.maze = 2
game.row = 5
game.col = 7
game.moves = 41
game.shade = _RGB32(255, 210, 0)
WriteSave("good.sav", SAVE_VERSION, game, 0)
WriteSave("short.sav", SAVE_VERSION, game, 6)
WriteSave("later.sav", SAVE_VERSION + 1, game, 0)

TryLoad("good.sav")
TryLoad("short.sav")
TryLoad("later.sav")
TryLoad("missing.sav")
SYSTEM

' Loads file f into game and says what came of it.
SUB TryLoad (f AS STRING)
    DIM game AS SavedGame
    IF LoadGame(f, BYREF game) THEN
        PRINT f; ": loaded, maze"; game.maze; "with"; game.moves; "moves"
    ELSE
        PRINT f; ": not loaded, a new game starts"
    END IF
END SUB

' Reads file f into game. Gives true when it did, and false, with game left as it was, when the file is missing,
' too short, or of another version.
FUNCTION LoadGame (f AS STRING, BYREF game AS SavedGame) RETURNS LONG
    DIM h AS LONG
    DIM version AS LONG
    IF NOT _FILEEXISTS(f) THEN EXIT FUNCTION
    h = FREEFILE
    OPEN f FOR BINARY AS #h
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

' Writes a save file f with the version given, then cuts it to `keep` bytes when keep is above 0.
SUB WriteSave (f AS STRING, version AS LONG, game AS SavedGame, keep AS LONG)
    DIM h AS LONG
    DIM whole AS STRING
    IF _FILEEXISTS(f) THEN KILL f
    h = FREEFILE
    OPEN f FOR BINARY AS #h
    PUT #h, 1, version
    PUT #h, , game
    CLOSE #h
    IF keep > 0 THEN
        h = FREEFILE
        OPEN f FOR BINARY AS #h
        whole = SPACE$(keep)
        GET #h, 1, whole
        CLOSE #h
        KILL f
        h = FREEFILE
        OPEN f FOR BINARY AS #h
        PUT #h, 1, whole
        CLOSE #h
    END IF
END SUB
```

Output:

```text
good.sav: loaded, maze 2 with 41 moves
short.sav: not loaded, a new game starts
later.sav: not loaded, a new game starts
missing.sav: not loaded, a new game starts
```
<!-- end generated -->

**Tip.** Check a save file's length with `LOF` and its version number before you read the rest. If either is wrong,
start a new game and leave the old file alone, rather than read bytes that mean something else.
<!-- src: tests\guide\topics\save-damaged; docs\reference\entries\lof.md -->

## In Gem Hunt

This version of the [Gem Hunt of the pictures guide](pictures-and-sprites.md#in-gem-hunt) saves the maze being
played when the player presses S. The next time it starts, its title screen offers to go on with that game.

What is saved is a `TYPE` after the version number. Every tile of the maze goes into one fixed-length string, row
by row, since a gem picked up has changed its tile:

```qb64
TYPE SavedGame
    maze AS INTEGER
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
    gemsLeft AS INTEGER
    tiles AS STRING * 165
END TYPE
```

`SaveGame` fills one from the game and writes it, as `save-binary` does. `LoadGame` checks the file as
`save-damaged` does. `RestoreGame` puts the maze back:

```qb64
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
```

The test starts with a save file in the program's folder, made by this program after 30 of the 79 moves of maze 1.
The title screen offers it:

![The title screen of Gem Hunt, with "C goes on with the game saved in maze 1."](save-gem-hunt.png)

The test presses C and plays the other 49 moves. The maze then ends "Out in 79 moves!", the count carried on from
the saved game. Then it saves at the start of maze 2 and gives up.

The whole program:

<!-- begin generated: topic:save-gem-hunt -->
```qb64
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
```

The program runs in a window. The test compares the screen it leaves with its reviewed recording, after the 54 keys of its script, `save-gem-hunt.keys`.
<!-- end generated -->

## In the reference

- [Files](../../reference/chapters/file-io.md), [Record files](../../reference/chapters/record-files.md) and
  [Lists and maps](../../reference/chapters/collections.md).
- The words: [`OPEN`](../../reference/entries/open.md), [`PUT`](../../reference/entries/put.md),
  [`GET`](../../reference/entries/get.md), [`LOF`](../../reference/entries/lof.md),
  [`_FILEEXISTS`](../../reference/entries/_fileexists.md), [`LIST`](../../reference/entries/list.md),
  [`MAP`](../../reference/entries/map.md).
