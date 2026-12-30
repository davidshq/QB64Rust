' TEST: check-fail
' Jumps into a `FINALLY` part, from the `TRY` part among them, a `GOSUB` in it, and `RESUME` in any part of a block that
' has one, also of a block around (spec `language/try-blocks`). `RESUME` in a block without a `FINALLY` part is free.
$EXTENSIONS:TRYCATCH
ON ERROR GOTO handler
GOTO tidy ' error
TRY
    IF x = 1 THEN GOTO tidy ' error
    x = 2
CATCH
    GOTO tidy ' error
FINALLY
    tidy:
    CLOSE #1
    GOSUB lines ' error
    ON TIMER(1) GOSUB lines
END TRY
END
lines:
RETURN
handler:
TRY
    RESUME NEXT ' error
CATCH
    TRY
        x = 3
        RESUME ' error
    CATCH
    END TRY
FINALLY
    RESUME back ' error
END TRY
back:
TRY
    RESUME NEXT
CATCH
END TRY
