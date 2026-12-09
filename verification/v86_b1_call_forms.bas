$EXTENSIONS:CALLPARENS
$CONSOLE:ONLY
' Verification (2026-12-08): the forms of a SUB call where CALLPARENS is on (OpenSpec change call-parens, spec
' language/procedures "A SUB call with parentheses"): two arguments, a blank before the parenthesis, CALL, a SUB
' with no parameters with `()` and without, a call in a one-line IF and after a colon. QB64pe rejects the
' $EXTENSIONS line, so this program is judged by tests\verification\diverged, the output of its twin v86_b2.
Show(3, 4)
Show (1, 2)
CALL Show(5, 6)
Refresh()
Refresh
IF 1 THEN Show(7, 8) ELSE Show(0, 0)
IF 0 THEN Show(0, 0) ELSE Show(9, 10)
Show(1, 1): Show(2, 2) ' a comment
SYSTEM

SUB Show (a AS LONG, b AS LONG)
    PRINT a + b
END SUB

SUB Refresh
    PRINT "refresh"
END SUB
