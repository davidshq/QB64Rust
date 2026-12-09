$CONSOLE:ONLY
' Verification (2026-12-06): the twin in plain QB64 of v84_e1, an exported C function (OpenSpec change modules, task
' 3.7): the C function add of v84_mod\calc.h declared under a dotted name with its ALIAS. v84_e1 prints what this
' prints.
DECLARE LIBRARY "v84_mod/calc"
    FUNCTION Calc.add& ALIAS "add" (BYVAL a AS LONG, BYVAL b AS LONG)
END DECLARE
PRINT Calc.add&(2, 3)
SYSTEM
