$CONSOLE:ONLY
' Verification (2026-12-08): with no extension, a SUB called with two arguments in parentheses and no CALL
' (OpenSpec change call-parens, spec language/procedures "CALLPARENS where it is off"). The parenthesis starts the
' first argument, and `(3, 4)` is no expression, so the line is refused.
Show(3, 4)
SYSTEM

SUB Show (a AS LONG, b AS LONG)
    PRINT a + b
END SUB
