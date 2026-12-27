' TEST: ir
' A block in a loop, with an `EXIT FOR`, a block in a `CATCH` part, and a header that can fail: the state is written
' before each jump that leaves a part (design D4 of `try-catch`).
$EXTENSIONS:TRYCATCH
FOR i% = 1 TO 3
    TRY
        IF ASC(a$) = i% THEN EXIT FOR
        OPEN a$ FOR INPUT AS #1
    CATCH
        TRY
            KILL a$
        CATCH
            PRINT ERR
        END TRY
    END TRY
NEXT
