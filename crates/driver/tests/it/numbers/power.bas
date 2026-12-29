' `^` with no result, in the edition `next`: a negative number to a power that is not whole, and 0 to a negative power.
$CONSOLE:ONLY
DIM n AS LONG = -8, z AS LONG, s AS SINGLE = -8, d AS DOUBLE = -8, x AS DOUBLE = .5, r AS DOUBLE = 3
TRY
    r = n ^ x
CATCH
    PRINT "LONG"; ERR; r
END TRY
TRY
    r = s ^ x
CATCH
    PRINT "SINGLE"; ERR; r
END TRY
TRY
    r = d ^ (1 / 3)
CATCH
    PRINT "DOUBLE"; ERR; r
END TRY
TRY
    r = (-8) ^ .5
CATCH
    PRINT "written"; ERR; r
END TRY
TRY
    r = z ^ -1
CATCH
    PRINT "0 to -1"; ERR; r
END TRY
TRY
    r = 0 ^ -x
CATCH
    PRINT "0 to -.5"; ERR; r
END TRY
' A whole power, one held in a DOUBLE too, and 0 to 0.
x = 3
PRINT n ^ 2; n ^ x; 2 ^ -1; (-2) ^ -1; z ^ 0; z ^ x; -8 ^ 2
SYSTEM
