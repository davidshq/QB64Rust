OPTION _EXPLICIT
TYPE PlayerState
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
END TYPE
DIM player AS PlayerState

player.row = 2
player.col = 3
player.moves = 0

player.col = player.col + 1
player.moves = player.moves + 1

PRINT "The player stands at row"; player.row; "column"; player.col
PRINT "Moves so far: " + _TOSTR$(player.moves)
END
