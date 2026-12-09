$CONSOLE:ONLY
' Verification (2026-12-07): the bounds of a dynamic array after ERASE, the state `ToArray` of an empty list
' leaves its array in (OpenSpec change lists-and-maps, spec language/collections "A list and an array", task
' 3.5). Each bound is read under a handler that prints ERR and ERL and resumes at the next statement.
ON ERROR GOTO handler
REDIM a$(5)
REDIM n(1 TO 3) AS LONG
ERASE a$
ERASE n
10 PRINT LBOUND(a$)
20 PRINT UBOUND(a$)
30 PRINT LBOUND(n)
40 PRINT UBOUND(n)
50 PRINT UBOUND(n) - LBOUND(n) + 1
REDIM a$(0 TO 1)
60 PRINT LBOUND(a$); UBOUND(a$)
SYSTEM

handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT
