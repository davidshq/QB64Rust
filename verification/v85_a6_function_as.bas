$CONSOLE:ONLY
' Verification (2026-12-07): a FUNCTION's result type written with `AS`, with no switch line (OpenSpec change
' lists-and-maps). Which line QB64pe rejects, and with what, is recorded here.
PRINT Twice(4)
SYSTEM

FUNCTION Twice (n AS LONG) AS LONG
    Twice = n * 2
END FUNCTION
