$CONSOLE:ONLY
' Verification (2026-12-08): the twin of v86_b1 in plain QB64, with CALL where v86_b1 has parentheses alone.
CALL Show(3, 4)
CALL Show(1, 2)
CALL Show(5, 6)
CALL Refresh
Refresh
IF 1 THEN CALL Show(7, 8) ELSE CALL Show(0, 0)
IF 0 THEN CALL Show(0, 0) ELSE CALL Show(9, 10)
CALL Show(1, 1): CALL Show(2, 2) ' a comment
SYSTEM

SUB Show (a AS LONG, b AS LONG)
    PRINT a + b
END SUB

SUB Refresh
    PRINT "refresh"
END SUB
