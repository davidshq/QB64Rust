$CONSOLE:ONLY
' Verification (2026-12-07): the twin of a list's missing index read in an expression (OpenSpec change
' lists-and-maps, design D7). An array's subscript out of range under RESUME NEXT: what the expression gives,
' whether the statement runs to its end, and ERR and ERL in the handler.
ON ERROR GOTO handler
DIM a(1) AS LONG
a(0) = 5
10 n = a(2) + 1: PRINT "same line"; n
PRINT "next line"
20 s$ = "<" + STR$(a(3)) + ">"
PRINT s$
SYSTEM

handler:
PRINT "err"; ERR; "erl"; ERL
RESUME NEXT
