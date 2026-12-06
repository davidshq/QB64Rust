$CONSOLE:ONLY
DIM start AS DOUBLE, elapsed AS DOUBLE, i AS LONG, total AS LONG

start = TIMER(0.001)

' The work to time.
FOR i = 1 TO 1000000
    total = total + i MOD 7
NEXT

elapsed = TIMER(0.001) - start
IF elapsed < 0 THEN elapsed = elapsed + 86400 ' the clock passed midnight

PRINT "The total is"; total
' A real program would print the time itself: PRINT "It took"; elapsed; "seconds."
' The test prints only whether it was quick, since the time differs from run to run.
IF elapsed < 5 THEN PRINT "It took less than 5 seconds." ELSE PRINT "It took 5 seconds or more."
SYSTEM
