$CONSOLE
$SCREENHIDE
' The rows and columns LOCATE takes in each screen mode (studies/58, section 4.2 c): the last of each it takes,
' row 0, and the rows WIDTH and VIEW PRINT change. The program starts in SCREEN 0 of 80 columns, and SCREEN 0
' is measured again after SCREEN 13. Each runs on the hidden screen; the output goes to the console.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

Say "the start: " + Fit$
DIM m(10) AS INTEGER
m(0) = 1: m(1) = 2: m(2) = 7: m(3) = 8: m(4) = 9: m(5) = 10: m(6) = 11: m(7) = 12: m(8) = 13: m(9) = 0
FOR i = 0 TO 9
    SCREEN m(i)
    Say "SCREEN" + STR$(m(i)) + ": " + Fit$
NEXT
SCREEN 0: WIDTH 80, 50
Say "SCREEN 0, WIDTH 80, 50: " + Fit$
SCREEN 12: WIDTH 80, 60
Say "SCREEN 12, WIDTH 80, 60: " + Fit$
SCREEN 0: WIDTH 80, 25: VIEW PRINT 5 TO 10
e = 0: LOCATE 4, 1: e4 = e
e = 0: LOCATE 11, 1: e11 = e
e = 0: LOCATE 25, 1: e25 = e
Say "SCREEN 0, VIEW PRINT 5 TO 10: row 4 error" + STR$(e4) + ", row 11 error" + STR$(e11) + ", row 25 error" + STR$(e25)
SYSTEM

handler:
e = ERR
RESUME NEXT

FUNCTION Fit$
    ' The rows and columns LOCATE takes are 1 to a last one: the search ends at the first it refuses, since each
    ' refusal is a handled error, and about 200 of them in each mode took longer than the runner's 60 s.
    r = 0: c = 0
    FOR k = 1 TO 70
        e = 0: LOCATE k, 1
        IF e THEN EXIT FOR
        r = k
    NEXT
    FOR k = 1 TO 130
        e = 0: LOCATE 1, k
        IF e THEN EXIT FOR
        c = k
    NEXT
    e = 0: LOCATE 0, 1: e0 = e
    e = 0: LOCATE 1, 0: e1 = e
    Fit$ = "rows" + STR$(r) + ", columns" + STR$(c) + ", row 0 error" + STR$(e0) + ", column 0 error" + STR$(e1)
END FUNCTION

SUB Say (t$)
    d& = _DEST
    _DEST _CONSOLE
    PRINT t$
    _DEST d&
END SUB
