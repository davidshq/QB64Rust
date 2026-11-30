$CONSOLE:ONLY
' Verification (2026-11-29, the community programs): a parameter of a DECLARE LIBRARY procedure may have the name
' of a procedure, as raylib-64's raylib.bi declares SetTextureWrap (texture AS Texture, BYVAL wrap AS LONG) beside
' raymath.bi's FUNCTION Wrap!. QB64pe does not check a library parameter's name against the procedures, whether
' the procedure is a library's (Wrap) or the program's (Twice). The parameter of a SUB of the program is checked:
' "Name already in use" (v79_b2).
DECLARE LIBRARY "./v79_b_lib"
    FUNCTION Wrap! (BYVAL value AS SINGLE)
END DECLARE
DECLARE LIBRARY "./v79_b_lib"
    SUB SetWrap (BYVAL wrap AS LONG)
    FUNCTION GetWrap& (BYVAL twice AS LONG)
END DECLARE
SetWrap 7
PRINT GetWrap&(0)
PRINT Wrap!(2.5)
PRINT Twice(4)
SYSTEM

FUNCTION Twice (x)
    Twice = x * 2
END FUNCTION
