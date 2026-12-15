$CONSOLE:ONLY
' Verification (2026-12-15): error 9 in the index of an argument, shared with BYREF or copied, where the language
' extension PARAMS is on (OpenSpec change parameter-passing). QB64pe rejects the $EXTENSIONS line, so this program
' is judged by its diverged output. Its twin v97_d2_byref_errors_twin writes no BYREF and passes the copies in
' parentheses; QB64pe records it, and the two print the same.
$EXTENSIONS:PARAMS
DIM v(1 TO 3) AS LONG
ON ERROR GOTO handler
i = 4
10 Bump BYREF v(i)
PRINT "after the SUB"; v(1)
20 PRINT Twice&(BYREF v(i)); "after the FUNCTION"
30 Show v(i)
PRINT "after the copy"
i = 2
40 Bump BYREF v(i)
PRINT v(2)
SYSTEM
handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

SUB Bump (BYREF x AS LONG)
    PRINT "in Bump"
    x = x + 1
END SUB

FUNCTION Twice& (BYREF x AS LONG)
    PRINT "in Twice"
    x = x * 2
    Twice& = x
END FUNCTION

SUB Show (x AS LONG)
    PRINT "in Show"; x
END SUB
