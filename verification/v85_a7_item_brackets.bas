$CONSOLE:ONLY
' Verification (2026-12-07): an item in square brackets, `a[0]`, on a plain array, with no switch line
' (OpenSpec change lists-and-maps). Which line QB64pe rejects, and with what, is recorded here.
DIM a(3) AS LONG
PRINT "before"
PRINT a[0]
PRINT "after"
SYSTEM
