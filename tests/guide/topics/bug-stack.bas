$CONSOLE:ONLY
' Prints the first and the last game. Two lines call ShowGame, and one of them passes a game that is not there.
CONST GAMES = 5
DIM SHARED moves(1 TO GAMES) AS INTEGER

moves(1) = 88
moves(2) = 95
moves(3) = 79
moves(4) = 101
moves(5) = 90

ShowGame(1)
ShowGame(LastGame)
SYSTEM

' Prints the moves of game n.
SUB ShowGame (n AS INTEGER)
    PRINT "Game"; n; "took"; moves(n); "moves"
END SUB

' The number of the last game: one too many, since it counts from 0.
FUNCTION LastGame RETURNS INTEGER
    LastGame = GAMES + 1
END FUNCTION
