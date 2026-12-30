' TEST: ir
' Blocks with a `FINALLY` part: each way out, nested blocks, and one inside a `FINALLY` part (design D2 of `try-finally`).
$EXTENSIONS:QB64RUST
DIM a AS STRING, i AS LONG
FOR i = 1 TO 3
    TRY
        IF ASC(a) = i THEN EXIT FOR
        TRY
            KILL a
            IF i = 2 THEN _CONTINUE
            IF i = 3 THEN EXIT FOR
        CATCH
            PRINT ERR
            GOTO after
        FINALLY
            PRINT "inner"
        END TRY
        after:
        PRINT "after"
    FINALLY
        TRY
            CLOSE #1
        FINALLY
            PRINT "last"
        END TRY
    END TRY
NEXT
PRINT Size(a)
FUNCTION Size (f AS STRING) RETURNS LONG
    TRY
        OPEN f FOR INPUT AS #1
        RETURN LOF(1)
    FINALLY
        CLOSE #1
    END TRY
END FUNCTION
