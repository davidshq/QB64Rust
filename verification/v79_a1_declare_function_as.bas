$CONSOLE:ONLY
' Verification (2026-11-29, the community programs): a DECLARE SUB or FUNCTION outside DECLARE LIBRARY may give
' the FUNCTION's type with AS after the parameters, as QB64_GJ_LIB's IMGADJ.BI does (27 programs of DRAW and 27
' of QB64_GJ_LIB). QB64pe skips such a DECLARE, so the type is not checked: CloneIt is declared AS LONG, MakeIt
' AS STRING and Half AS _UNSIGNED _INTEGER64, while their FUNCTION lines make them LONG, SINGLE and SINGLE.
DECLARE FUNCTION CloneIt (x AS LONG) AS LONG
DECLARE FUNCTION MakeIt AS STRING
DECLARE FUNCTION Half (x AS LONG) AS _UNSIGNED _INTEGER64
PRINT CloneIt&(3)
PRINT MakeIt
PRINT Half(7)
SYSTEM

FUNCTION CloneIt& (x AS LONG)
    CloneIt& = x * 2
END FUNCTION

FUNCTION MakeIt
    MakeIt = 2.5
END FUNCTION

FUNCTION Half (x AS LONG)
    Half = x / 2
END FUNCTION
