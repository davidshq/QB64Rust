' TEST: check-fail
' A `GOSUB` in a block (its lines stand outside the block, which would not take their errors), the `RETURN` of one, and a
' `TRY` in `SUB _GL`, which runs beside the program and shares its pending error. `ON TIMER(…) GOSUB` only sets a handler.
$EXTENSIONS:TRYCATCH
TRY
    GOSUB lines
    ON x GOSUB lines, lines
CATCH
    GOSUB lines
    ON TIMER(1) GOSUB lines
END TRY
END
lines:
TRY
    RETURN
CATCH
END TRY
RETURN
SUB _GL
    TRY
        x = 1
    CATCH
    END TRY
END SUB
