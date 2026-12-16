$CONSOLE:ONLY
' Verification (2026-12-16): the order of reads in a plain join, beside v95_c1_interp_copies. In s + Bang$,
' where Bang$ changes s, QB64pe reads s after the call: the line prints B!. An interpolated string takes the
' text of s first instead (v95_c1); the plain join keeps QB64pe's order.
DIM SHARED s AS STRING, a(2) AS STRING
s = "A"
PRINT s + Bang$
s = "A"
PRINT s + "-" + Bang$
a(1) = "x"
PRINT a(1) + SetA$
SYSTEM

FUNCTION Bang$
    s = "B"
    Bang$ = "!"
END FUNCTION

FUNCTION SetA$
    a(1) = "y"
    SetA$ = "|"
END FUNCTION
