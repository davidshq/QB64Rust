$CONSOLE:ONLY
' Verification (2026-12-07): the array twin of v85_d2 (OpenSpec change lists-and-maps, spec language/collections
' "A list's items by index", "Read and replace"; design D7). The same statements on arrays of two elements:
' a read and a replace, and under RESUME NEXT a subscript out of range in a read, as a store's target, below 0,
' and an index rounded as a subscript is.
ON ERROR GOTO handler
DIM names(1) AS STRING
names(0) = "Ann"
names(1) = "Bob"
names(1) = "Bea"
PRINT names(0); names(1)
10 PRINT "read ["; names(2); "]": PRINT "same line"
DIM n(1) AS LONG
n(0) = 5
n(1) = 6
20 k = n(2) + 1: PRINT "same line"; k
30 names(2) = "Cy": PRINT "count"; UBOUND(names) + 1
40 n(2) = Side&(7): PRINT "same line"; n(0); n(1)
50 n(-1) = 9: PRINT "count"; UBOUND(n) + 1
n(0.6) = 8
PRINT "rounded"; n(1); n(1.4)
PRINT "next line"
SYSTEM

handler:
PRINT "err"; ERR; "erl"; ERL
RESUME NEXT

FUNCTION Side& (v AS LONG)
    PRINT "side"; v
    Side& = v
END FUNCTION
