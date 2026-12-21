$CONSOLE:ONLY
' QB64pe accepts END SUB closing a FUNCTION and END FUNCTION closing a SUB, as QuickPakPro's PRO.BAS writes them
' (found by the community check, 2026-12-21). Each procedure then works as its header says: the FUNCTION returns its
' value, EXIT FUNCTION leaves it, and the SUB runs. QuickBASIC 4.5 rejects both forms.
PRINT Twice(21)
PRINT Sign(-5); Sign(0); Sign(7)
Hello "world"
PRINT Twice(Twice(1))
SYSTEM

FUNCTION Twice (x)
    Twice = x * 2
END SUB

FUNCTION Sign (n)
    IF n = 0 THEN Sign = 0: EXIT FUNCTION
    Sign = n / ABS(n)
END SUB

SUB Hello (who$)
    PRINT "hello, "; who$
END FUNCTION
