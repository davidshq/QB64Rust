$CONSOLE:ONLY
' Verification (2026-12-07): `FOR EACH n IN a` over a variable, with no switch line (OpenSpec change
' lists-and-maps). What QB64pe gives is recorded here; `v81_a3` holds the same over an enum's name.
DIM a AS LONG
PRINT "before"
FOR EACH n IN a
    PRINT n
NEXT
PRINT "after"
SYSTEM
