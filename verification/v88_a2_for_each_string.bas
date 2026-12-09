$CONSOLE:ONLY
' Verification (2026-12-09): `FOR EACH c IN s$` over a string variable, with no switch line (OpenSpec change
' utf8-strings). What QB64pe gives is recorded here; `v85_a5` holds the same over a LONG.
DIM c AS LONG
s$ = "ab"
PRINT "before"
FOR EACH c IN s$
    PRINT c
NEXT
PRINT "after"
SYSTEM
