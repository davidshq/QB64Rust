$CONSOLE:ONLY
' Verification (2026-11-30): error 5 of ASC("") under a handler that fixes the cause and ends in RESUME, the
' model for an enum conversion run again (OpenSpec change extensions-switch-enum).
ON ERROR GOTO handler
s$ = ""
visits = 0
10 a = ASC(s$)
PRINT "a ="; a; "handler visits:"; visits
SYSTEM

handler:
visits = visits + 1
PRINT "error"; ERR; "at"; ERL
s$ = "A"
RESUME
