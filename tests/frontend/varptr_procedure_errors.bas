' TEST: check-fail
$CONSOLE:ONLY
' Errors of qbasic-testcases (design D3, D4; verification\v61_c5-c7, m_*):
' ABSOLUTE without CALL and CALL ABSOLUTE without parentheses ("Syntax error", "Expected CALL sub-name (...)");
' a TYPE member named PRINT ("Name already in use") and one with a single leading underscore ("Invalid name").
' None is "not supported yet".
TYPE r1
    print AS LONG
END TYPE
TYPE r2
    _mine AS LONG
END TYPE
DIM code(1) AS INTEGER
ABSOLUTE (VARPTR(code(0)))
CALL ABSOLUTE VARPTR(code(0))
SYSTEM
