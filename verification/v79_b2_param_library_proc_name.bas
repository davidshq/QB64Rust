$CONSOLE:ONLY
' Verification (2026-11-29): a parameter of a SUB of the program may not have the name of a procedure, even of a
' DECLARE LIBRARY one: "Name already in use" at the SUB line. Only a library procedure's parameter may (v79_b1).
DECLARE LIBRARY "./v79_b_lib"
    FUNCTION Wrap! (BYVAL value AS SINGLE)
END DECLARE
SetIt 1
SYSTEM

SUB SetIt (wrap AS LONG)
    PRINT wrap
END SUB
