' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "An array parameter declared by an enum" and "A plain array parameter does not resize an
' enum's array": the error scenarios.
ENUM Side
    None
    Union
    Rebel
END ENUM
ENUM Phase
    Start
END ENUM
REDIM cash(Side) AS LONG
DIM scores(1 TO 3) AS LONG, losses(Side, 1 TO 12) AS LONG
' An array of numbers for a parameter declared by an enum.
Total scores()
' The dimensions in another order.
Months2 losses()
' A SUB that resizes a plain parameter, and one step further.
Grow cash()
Outer cash()
' A SUB that keeps the enum: no error.
Grow2 cash()

SUB Total (a(Side) AS LONG)
    PRINT a(Side.Union)
    PRINT a(1)
END SUB

SUB Months (l(Side, LONG) AS LONG)
    PRINT l(Side.Rebel, 3)
    PRINT l(1, 3)
    PRINT l(Side.Rebel, Side.Union)
END SUB

SUB Months2 (m(LONG, Side) AS LONG)
END SUB

SUB Only (n(LONG) AS LONG)
END SUB

SUB Grow (a() AS LONG)
    REDIM a(1 TO 12) AS LONG
END SUB

SUB Outer (a() AS LONG)
    Grow a()
END SUB

SUB Grow2 (a(Side) AS LONG)
    REDIM _PRESERVE a(Side) AS LONG
END SUB
