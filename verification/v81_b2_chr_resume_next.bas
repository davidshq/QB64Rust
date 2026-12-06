$CONSOLE:ONLY
' Verification (2026-11-30): error 5 of CHR$(-1) under RESUME NEXT, the model for ENUMNAME$ of a value that is
' no member (OpenSpec change extensions-switch-enum). Shows ERL, where the program goes on, and whether the
' string assigned is changed.
ON ERROR GOTO handler
n = -1
s$ = "old"
10 s$ = CHR$(n): PRINT "rest of line 10"
20 PRINT "line 20, s$ = ["; s$; "]"
t$ = "old"
30 t$ = "<" + CHR$(n) + ">"
PRINT "after 30, t$ = ["; t$; "]"
SYSTEM

handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT
