$ASSERTS
$CONSOLE:ONLY
' bug-average with an _ASSERT that states what must be true before it divides: one element for each game.
CONST GAMES = 5
DIM moves(5) AS INTEGER
DIM total AS INTEGER
DIM count AS INTEGER
DIM i AS INTEGER

moves(1) = 88
moves(2) = 95
moves(3) = 79
moves(4) = 101
moves(5) = 90

total = 0
FOR i = LBOUND(moves) TO UBOUND(moves)
    total = total + moves(i)
NEXT
count = UBOUND(moves) - LBOUND(moves) + 1
_ASSERT count = GAMES, "count is " + _TOSTR$(count) + ", but there are " + _TOSTR$(GAMES) + " games"
PRINT "Total moves:"; total
PRINT "Average:"; total / count
SYSTEM
