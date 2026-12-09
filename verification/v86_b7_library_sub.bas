$EXTENSIONS:CALLPARENS
$CONSOLE:ONLY
' Verification (2026-12-08): a SUB of a DECLARE LIBRARY block called with parentheses where CALLPARENS is on
' (OpenSpec change call-parens, spec language/procedures "A SUB call with parentheses"). Its parameter has no
' BYVAL, so `bump_it(n)` passes n itself and `bump_it((n))` a copy. QB64pe rejects the $EXTENSIONS line, so this
' program is judged by tests\verification\diverged, the output of its twin v86_b8.
DECLARE LIBRARY "v86_mod/bump"
    SUB bump_it (v AS LONG)
END DECLARE
DIM n AS LONG
n = 1
bump_it(n)
PRINT n
bump_it((n))
PRINT n
SYSTEM
