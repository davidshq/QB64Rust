$CONSOLE:ONLY
' Verification (2026-12-08): the twin of v86_b3 in plain QB64, with CALL where v86_b3 has parentheses alone.
DIM n AS LONG, a(2) AS LONG
n = 1
CALL Bump(n)
PRINT "Bump(n):"; n
CALL Bump((n))
PRINT "Bump((n)):"; n
CALL Bump(n + 0)
PRINT "Bump(n + 0):"; n
a(1) = 5
CALL Bump(a(1))
PRINT "Bump(a(1)):"; a(1)
CALL Pair(n, a(1))
PRINT "Pair(n, a(1)):"; n; a(1)
SYSTEM

SUB Bump (x AS LONG)
    x = x + 1
END SUB

SUB Pair (x AS LONG, y AS LONG)
    x = x * 10
    y = y * 10
END SUB
