$CONSOLE:ONLY
' Verification (2026-11-30): error 5 of ASC("") under RESUME NEXT with an argument that has a side effect, and
' inside a larger expression, the model for an enum conversion (OpenSpec change extensions-switch-enum).
DIM SHARED counted AS LONG, checked AS LONG
ON ERROR GOTO handler
10 a = ASC(Blank$)
PRINT "Blank$ called"; counted; "time(s)"
s$ = ""
20 IF ASC(s$) = 0 OR Check& THEN PRINT "THEN ran" ELSE PRINT "ELSE ran"
PRINT "Check& called"; checked; "time(s)"
30 IF Check& OR ASC(s$) = 0 THEN PRINT "THEN ran" ELSE PRINT "ELSE ran"
PRINT "Check& called"; checked; "time(s)"
SYSTEM

handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

FUNCTION Blank$
    counted = counted + 1
    Blank$ = ""
END FUNCTION

FUNCTION Check&
    checked = checked + 1
    Check& = -1
END FUNCTION
