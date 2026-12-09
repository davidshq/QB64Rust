$CONSOLE:ONLY
' Verification (2026-12-07): `a.Add 1` where `a` is declared nowhere (OpenSpec change lists-and-maps). In
' QB64 it reads as a call of a SUB named `a.Add`, which does not exist. What QB64pe gives is recorded here.
PRINT "before"
a.Add 1
PRINT "after"
SYSTEM
