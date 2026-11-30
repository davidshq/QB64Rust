$CONSOLE:ONLY
' Verification (2026-11-29): on a FUNCTION line itself, AS after the parameters is an error; the FUNCTION's
' type is given by a suffix on its name. Only a DECLARE outside DECLARE LIBRARY takes it (v79_a1).
PRINT CloneIt(3)

FUNCTION CloneIt (x AS LONG) AS LONG
    CloneIt = x * 2
END FUNCTION
