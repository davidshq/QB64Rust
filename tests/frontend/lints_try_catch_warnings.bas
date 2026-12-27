' TEST: warnings
' The lints read each part of a `TRY` block as a list of its own (OpenSpec change `try-catch`, design D9).
' `unreachable`: after `EXIT SUB` in the `TRY` part of `Leaves` (line 15) and in its `CATCH` part (line 18). Quiet:
' the `CATCH` part below that `EXIT SUB`, and the statement after `ERROR` in `Sets`. `never-set`: `missing` in
' `Sets`, read in the `CATCH` part only. Quiet: `found`, set in the `TRY` part and read in the `CATCH` part, and
' `number`, set in the `CATCH` part and read after the block.
$EXTENSIONS:TRYCATCH
$CONSOLE:ONLY
Leaves
Sets
SUB Leaves
    TRY
        PRINT "a"
        EXIT SUB
        PRINT "dead 1"
    CATCH
        EXIT SUB
        PRINT "dead 2"
    END TRY
    PRINT "quiet"
END SUB
SUB Sets
    DIM found AS LONG, missing AS LONG, number AS LONG
    TRY
        found = 1
        ERROR 100
        PRINT "quiet"
    CATCH
        number = ERR
        PRINT found; missing
    END TRY
    PRINT number
END SUB
