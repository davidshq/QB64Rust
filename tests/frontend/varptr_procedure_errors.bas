' TEST: check-fail
$CONSOLE:ONLY
' Errors of qbasic-testcases (design D2-D4; verification\v61_px8, c5-c7, m_*): a fixed-length string variable passed
' to a parameter whose address is taken, also one whose own address is taken (the old compiler's internal error);
' ABSOLUTE without CALL and CALL ABSOLUTE without parentheses ("Syntax error", "Expected CALL sub-name (...)");
' a TYPE member named PRINT ("Name already in use") and one with a single leading underscore ("Invalid name").
' None is "not supported yet".
TYPE r1
    print AS LONG
END TYPE
TYPE r2
    _mine AS LONG
END TYPE
DIM code(1) AS INTEGER, f AS STRING * 3, g AS STRING * 3
u f
code(0) = VARPTR(g)
u g
ABSOLUTE (VARPTR(code(0)))
CALL ABSOLUTE VARPTR(code(0))
SYSTEM

SUB u (s$)
    PRINT SADD(s$)
END SUB
