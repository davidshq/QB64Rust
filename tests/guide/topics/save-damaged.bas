$CONSOLE:ONLY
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
