$CONSOLE:ONLY
' Verification (D-126): a fixed-length string larger than all the room left in conventional memory. Each level of
' the SUB takes 3,500 bytes of the 64 KB there, so level 19 does not fit.
PRINT "start"
deeper 1
PRINT "wrong: it fitted"
SYSTEM

SUB deeper (n AS INTEGER)
    DIM f AS STRING * 3500
    f = "x"
    x& = VARPTR(f)
    IF n < 25 THEN deeper n + 1
END SUB
