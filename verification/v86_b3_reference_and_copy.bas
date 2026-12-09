$EXTENSIONS:CALLPARENS
$CONSOLE:ONLY
' Verification (2026-12-08): where CALLPARENS is on, `Bump(n)` passes n itself and `Bump((n))` a copy (OpenSpec
' change call-parens, spec language/procedures "The parentheses of a call are not part of its argument"). An
' expression and an element of an array are passed as with CALL. QB64pe rejects the $EXTENSIONS line, so this
' program is judged by tests\verification\diverged, the output of its twin v86_b4.
DIM n AS LONG, a(2) AS LONG
n = 1
Bump(n)
PRINT "Bump(n):"; n
Bump((n))
PRINT "Bump((n)):"; n
Bump(n + 0)
PRINT "Bump(n + 0):"; n
a(1) = 5
Bump(a(1))
PRINT "Bump(a(1)):"; a(1)
Pair(n, a(1))
PRINT "Pair(n, a(1)):"; n; a(1)
SYSTEM

SUB Bump (x AS LONG)
    x = x + 1
END SUB

SUB Pair (x AS LONG, y AS LONG)
    x = x * 10
    y = y * 10
END SUB
