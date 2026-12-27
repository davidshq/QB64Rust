$CONSOLE:ONLY
' Verification (D-126): a value of a TYPE larger than all the room left in conventional memory. Each level of the SUB
' takes 3,500 bytes of the 64 KB there, so level 19 does not fit.
TYPE record
    number AS LONG
    text AS STRING * 3496
END TYPE
PRINT "start"
deeper 1
PRINT "wrong: it fitted"
SYSTEM

SUB deeper (n AS INTEGER)
    DIM r AS record
    r.number = n
    x& = VARPTR(r.number)
    IF n < 25 THEN deeper n + 1
END SUB
