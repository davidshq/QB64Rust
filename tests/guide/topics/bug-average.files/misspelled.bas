$CONSOLE:ONLY
' bug-average with total misspelled on one line, which the edition next does not compile.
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
    total = totl + moves(i)
NEXT
count = UBOUND(moves) - LBOUND(moves) + 1
PRINT "Total moves:"; total
PRINT "Average:"; total / count
SYSTEM
