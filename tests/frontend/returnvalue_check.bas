' TEST: check-ok
' Spec language/procedures, where RETURNVALUE is on: "RETURN with a value in a FUNCTION" (a loop, a name or a
' number, a one-line IF, the name and EXIT FUNCTION), "RETURN leaves a SUB" (RETURN and EXIT SUB), and "GOSUB is
' off where RETURNVALUE is on" (a timer with a SUB, GOTO). Their output is the verification family's.
$EXTENSIONS:RETURNVALUE
PRINT Find%; Row%; Ten%; Sign%(3); Sign%(-3); Two%
Show
ShowExit
ON TIMER(2) Tick
GOTO done
PRINT "skipped"
done:

FUNCTION Find%
    FOR i = 1 TO 5
        IF i = 3 THEN RETURN i
    NEXT
    RETURN 0
END FUNCTION

FUNCTION Row%
    row = 7
    RETURN row
END FUNCTION

FUNCTION Ten%
    RETURN 10
END FUNCTION

FUNCTION Sign% (x AS LONG)
    IF x > 0 THEN RETURN 1 ELSE RETURN 2
END FUNCTION

FUNCTION Two%
    Two% = 2
    EXIT FUNCTION
END FUNCTION

SUB Show
    PRINT "a"
    RETURN
    PRINT "b"
END SUB

SUB ShowExit
    PRINT "a"
    EXIT SUB
    PRINT "b"
END SUB

SUB Tick
    PRINT "tick"
END SUB
