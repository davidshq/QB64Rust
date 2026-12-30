' TEST: warnings
' The lints read the `FINALLY` part as a list of its own (OpenSpec change `try-finally`, design D8). `unreachable`: after
' `EXIT SUB` in the `TRY` part (line 13). Quiet: the `FINALLY` part, and the statement after the block. `never-set`:
' `missing`, read in the `FINALLY` part only. Quiet: `found`, set in the `TRY` part and read in the `FINALLY` part.
$EXTENSIONS:TRYCATCH
$CONSOLE:ONLY
Leaves
SUB Leaves
    DIM found AS LONG, missing AS LONG
    TRY
        found = 1
        EXIT SUB
        PRINT "dead"
    FINALLY
        PRINT found; missing
    END TRY
    PRINT "quiet"
END SUB
