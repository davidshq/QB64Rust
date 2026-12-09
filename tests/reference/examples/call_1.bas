$CONSOLE:ONLY
CALL Show(1, 2)
CALL Show(3, 4)
END

SUB Show (a AS INTEGER, b AS INTEGER)
    PRINT "a ="; a; "b ="; b
END SUB
