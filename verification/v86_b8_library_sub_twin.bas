$CONSOLE:ONLY
' Verification (2026-12-08): the twin of v86_b7 in plain QB64, with CALL where v86_b7 has parentheses alone.
DECLARE LIBRARY "v86_mod/bump"
    SUB bump_it (v AS LONG)
END DECLARE
DIM n AS LONG
n = 1
CALL bump_it(n)
PRINT n
CALL bump_it((n))
PRINT n
SYSTEM
