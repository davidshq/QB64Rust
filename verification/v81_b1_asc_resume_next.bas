$CONSOLE:ONLY
' Verification (2026-11-30): error 5 of ASC("") under RESUME NEXT, the model for an enum conversion that fails
' (OpenSpec change extensions-switch-enum, "A conversion's error behaves as a built-in function's"). Shows ERL,
' where the program goes on, and whether the variable assigned is changed.
ON ERROR GOTO handler
s$ = ""
a = 7
10 a = ASC(s$): PRINT "rest of line 10"
20 PRINT "line 20, a ="; a
b = 7
30 b = ASC(s$) + 1
PRINT "after 30, b ="; b
SYSTEM

handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT
