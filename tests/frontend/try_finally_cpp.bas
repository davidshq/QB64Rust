' TEST: cpp
' A block with a `FINALLY` part, in the main module and in a procedure: the way out, the wait and the switch.
$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
DIM n AS LONG
TRY
    TRY
        n = Size("a.txt")
    FINALLY
        PRINT "tidy"
    END TRY
CATCH
    PRINT ERR
END TRY
TRY
    KILL "b.txt"
FINALLY
    PRINT n
END TRY
FUNCTION Size (f AS STRING) RETURNS LONG
    TRY
        OPEN f FOR INPUT AS #1
        RETURN LOF(1)
    FINALLY
        CLOSE #1
    END TRY
END FUNCTION
