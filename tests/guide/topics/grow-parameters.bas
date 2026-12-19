$CONSOLE:ONLY
' Two ways for a SUB to get what it works on: from DIM SHARED variables, or as parameters.
DIM SHARED who AS STRING
DIM SHARED moves AS INTEGER

' The first way: the SUB reads the shared variables, so each caller must set them before the call.
who = "Ann"
moves = 88
ShowShared()
who = "Bob"
moves = 95
ShowShared()

' The second way: the SUB takes what it needs, and the call says what that is.
Show("Ann", 88)
Show("Bob", 95)

' A FUNCTION gives its answer back, in place of leaving it in a shared variable.
PRINT "Ann took"; PerGem(88, 4); "moves a gem"
SYSTEM

' Reads who and moves, which any line of the program may have changed.
SUB ShowShared
    PRINT who; " took"; moves; "moves"
END SUB

' Uses only its parameters.
SUB Show (player AS STRING, count AS INTEGER)
    PRINT player; " took"; count; "moves"
END SUB

' The moves for each gem found.
FUNCTION PerGem (count AS INTEGER, gems AS INTEGER) RETURNS SINGLE
    PerGem = count / gems
END FUNCTION
