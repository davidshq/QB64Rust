$CONSOLE:ONLY
' Verification (2026-12-15): the twin of v97_d1_byref_errors in plain QB64 (OpenSpec change parameter-passing): no
' BYREF, since a plain variable of the parameter's type is shared, and the copy in parentheses. QB64pe records it;
' v97_d1 must print the same.
DIM v(1 TO 3) AS LONG
ON ERROR GOTO handler
i = 4
10 Bump v(i)
PRINT "after the SUB"; v(1)
20 PRINT Twice&(v(i)); "after the FUNCTION"
30 Show (v(i))
PRINT "after the copy"
i = 2
40 Bump v(i)
PRINT v(2)
SYSTEM
handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

SUB Bump (x AS LONG)
    PRINT "in Bump"
    x = x + 1
END SUB

FUNCTION Twice& (x AS LONG)
    PRINT "in Twice"
    x = x * 2
    Twice& = x
END FUNCTION

SUB Show (x AS LONG)
    PRINT "in Show"; x
END SUB
