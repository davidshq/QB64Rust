$CONSOLE:ONLY
' Verification (2026-12-07): the twin of a store into a list's missing index (OpenSpec change
' lists-and-maps, design D7). An array's subscript out of range as the target of an assignment under
' RESUME NEXT: whether the right side is evaluated, what is stored, and ERR and ERL in the handler.
ON ERROR GOTO handler
DIM a(1) AS LONG
a(0) = 5
10 a(2) = Side&(7): PRINT "same line"; a(0); a(1)
PRINT "next line"
SYSTEM

handler:
PRINT "err"; ERR; "erl"; ERL
RESUME NEXT

FUNCTION Side& (n AS LONG)
    PRINT "side"; n
    Side& = n
END FUNCTION
