$CONSOLE:ONLY
' The error numbers that libqb and the generated C++ never raise themselves, so that only ERROR n raises them
' (studies/58, section 3.2, "ERROR Codes"): each is raised by ERROR n under ON ERROR, and the handler prints ERR and
' _ERRORMESSAGE$. Then ERROR 0, a number with no message, and a trappable number above 255.
DATA 1,7,8,12,14,16,17,18,19,24,25,26,27,29,30,33,35,37,38,40,56,57,58,61,67,69,71,72,73,74,0,15,99,258,-1
ON ERROR GOTO handler
DO
    READ n
    ERROR n
LOOP UNTIL n = -1
PRINT "done"
SYSTEM

handler:
PRINT "ERROR"; n; "gives ERR"; ERR; _ERRORMESSAGE$
RESUME NEXT
