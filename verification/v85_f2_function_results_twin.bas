$CONSOLE:ONLY
' Verification (2026-12-07): the plain-QB64 twin of v85_f1_function_results (OpenSpec change lists-and-maps,
' task 5.2). Where v85_f1 returns a list, a SUB fills an array parameter; where it writes AS LONG and AS
' STRING after the parameter list, the name takes a suffix. The output of the lines that match is the same:
' " 2 y", " 8", "hello Ann", " 2  2 ca".
REDIM names(0) AS STRING, other(0) AS STRING
Pair names(), "x", "y"
PRINT UBOUND(names) + 1; names(1)
PRINT Twice&(4)
PRINT Greet$("Ann")
Pair other(), "a", "b"
Pair names(), "c", "d"
PRINT UBOUND(names) + 1; UBOUND(other) + 1; names(0); other(0)
SYSTEM

SUB Pair (l() AS STRING, a AS STRING, b AS STRING)
    REDIM l(0 TO 1) AS STRING
    l(0) = a
    l(1) = b
END SUB

FUNCTION Twice& (n AS LONG)
    Twice& = n * 2
END FUNCTION

FUNCTION Greet$ (nm AS STRING)
    Greet$ = "hello " + nm
END FUNCTION
