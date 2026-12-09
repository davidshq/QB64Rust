$CONSOLE:ONLY
' Verification (2026-12-08): with no extension, `Bump(n)` passes a copy of n, since the parentheses are the
' argument's; `Bump n` and `CALL Bump(n)` pass n itself (OpenSpec change call-parens, spec language/procedures
' "The parentheses of a call are not part of its argument", scenario "The same line with the extension off").
DIM n AS LONG
n = 1
Bump(n)
PRINT "Bump(n):"; n
Bump n
PRINT "Bump n:"; n
CALL Bump(n)
PRINT "CALL Bump(n):"; n
SYSTEM

SUB Bump (x AS LONG)
    x = x + 1
END SUB
