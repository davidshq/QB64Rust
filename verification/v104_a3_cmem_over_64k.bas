$CONSOLE:ONLY
' Verification (D-126): a fixed-length string of more than 64 KB whose address is taken, which never fits in
' conventional memory.
PRINT "start"
big
PRINT "wrong: it fitted"
SYSTEM

SUB big
    DIM f AS STRING * 70000
    f = "x"
    x& = VARPTR(f)
END SUB
