' TEST: cpp
' The test after a statement of a `TRY` part, of a `CATCH` part, and of a procedure that a `TRY` part may call; a store
' and a built-in statement that are not carried out once an error is pending.
$EXTENSIONS:TRYCATCH
DIM n AS LONG
TRY
    n = Size&("a.txt")
    KILL "b" + STR$(Size&("b.txt"))
CATCH
    PRINT ERR
END TRY
FUNCTION Size& (f AS STRING)
    OPEN f FOR INPUT AS #1
    Size& = LOF(1)
    TRY
        CLOSE #1
    CATCH
    END TRY
END FUNCTION
