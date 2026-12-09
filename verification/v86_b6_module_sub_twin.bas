$CONSOLE:ONLY
' Verification (2026-12-08): the twin of v86_b5 in plain QB64, with a dotted SUB name and CALL.
CALL Words.Show(3, 4)
CALL Words.Show(1, 2)
SYSTEM

SUB Words.Show (a AS LONG, b AS LONG)
    Twice a + b
END SUB

SUB Twice (n AS LONG)
    PRINT 2 * n
END SUB
