' TEST: check-fail
' Spec language/procedures, "GOSUB is off where RETURNVALUE is on": GOSUB in the main module and in a SUB,
' ON n GOSUB, RETURN in the main module bare and with a label or a line number, and the GOSUB label form of
' ON TIMER, ON KEY and ON STRIG. Each error says to write a SUB.
$EXTENSIONS:RETURNVALUE
n = 1
GOSUB work
ON n GOSUB work, work
ON TIMER(2) GOSUB work
ON KEY(1) GOSUB work
ON STRIG(0) GOSUB work
END
work:
PRINT "w"
RETURN
RETURN work
10 RETURN 10

SUB Show
    GOSUB lab
    lab:
END SUB
