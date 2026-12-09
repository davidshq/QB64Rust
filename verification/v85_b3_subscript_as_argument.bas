$CONSOLE:ONLY
' Verification (2026-12-07): the twin of a list's missing index passed to a SUB (OpenSpec change
' lists-and-maps, design D7). An array's subscript out of range as a SUB's argument under RESUME NEXT:
' whether the SUB is called, with what, and ERR and ERL in the handler.
ON ERROR GOTO handler
DIM a(1) AS LONG
a(0) = 5
10 Bump a(2): PRINT "same line"; a(0); a(1)
20 Bump (a(3)): PRINT "in parentheses"
PRINT "next line"
SYSTEM

handler:
PRINT "err"; ERR; "erl"; ERL
RESUME NEXT

SUB Bump (n AS LONG)
    PRINT "bump"; n
    n = n + 1
END SUB
