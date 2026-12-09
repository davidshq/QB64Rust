$EXTENSIONS:MODULES
MODULE Words
EXPORT Tidy, Trim, Tidy
EXPORT total, count, size
TYPE Pt
    w AS LONG
END TYPE
DIM total AS LONG
DIM SHARED size AS Pt
FUNCTION Tidy$ (s AS STRING)
    Tidy$ = s
END FUNCTION
SUB Counter
    DIM count AS LONG
    count = 1
END SUB
