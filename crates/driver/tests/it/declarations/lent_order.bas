' When a call's loan of an array begins and ends: an argument before or after the element raises, and calls in one line.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
DIM SHARED b() AS LONG, c() AS STRING
DIM n AS LONG
REDIM b(3), c(3)
TRY
    First(Fails(1), BYREF b(1))
CATCH
    PRINT "first"; ERR
END TRY
TRY
    First(1, BYREF b(99))
CATCH
    PRINT "index"; ERR
END TRY
TRY
    n = Fn(Fails(1), BYREF b(1)) + Fn(1, BYREF b(2))
CATCH
    PRINT "function"; ERR
END TRY
TRY
    n = Fn(1, BYREF b(1)) + Fn(Fails(2), BYREF b(2))
CATCH
    PRINT "second"; ERR
END TRY
TRY
    Mixed(BYREF c(1), Fails(1), BYREF b(1))
CATCH
    PRINT "mixed"; ERR
END TRY
TRY
    Mixed(BYREF c(1), Fn(1, BYREF b(1)), BYREF b(1))
CATCH
    PRINT "nested"; ERR
END TRY
IF Fn(1, BYREF b(1)) > 0 AND Fn(2, BYREF b(2)) > 0 THEN PRINT "both"
WHILE Fn(1, BYREF b(1)) = 0
WEND
SELECT CASE Fn(3, BYREF b(1))
    CASE 3: PRINT "case"
END SELECT
PRINT Fn(4, BYREF b(1)); Fn(5, BYREF b(2)); c(1)
' Still held: a resize inside the outer call.
Outer(BYREF b(1))
REDIM b(8)
REDIM c(9)
PRINT UBOUND(b); UBOUND(c)
SYSTEM
FUNCTION Fails (n AS LONG) RETURNS LONG
    ERROR 200 + n
    RETURN n
END FUNCTION
SUB First (n AS LONG, BYREF x AS LONG)
    x = n
END SUB
FUNCTION Fn (n AS LONG, BYREF x AS LONG) RETURNS LONG
    x = n
    RETURN n
END FUNCTION
SUB Mixed (BYREF s AS STRING, n AS LONG, BYREF x AS LONG)
    s = "m"
END SUB
SUB Outer (BYREF x AS LONG)
    TRY
        First(Fails(1), BYREF b(2))
    CATCH
        PRINT "inner"; ERR
    END TRY
    First(1, BYREF b(2))
    TRY
        REDIM b(20)
    CATCH
        PRINT "held"; ERR
    END TRY
END SUB
