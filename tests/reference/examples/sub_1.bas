$CONSOLE:ONLY
n& = 1
CALL Bump(n&)
PRINT "After CALL Bump(n&), n& ="; n&
CALL Bump((n&))
PRINT "After CALL Bump((n&)), n& ="; n&
CALL Greet("Ney", 2)
END

SUB Bump (x AS LONG)
    x = x + 1
END SUB

SUB Greet (who AS STRING, times AS INTEGER)
    FOR i = 1 TO times
        PRINT "Hello, "; who
    NEXT i
END SUB
