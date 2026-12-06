$EXTENSIONS:ENUM
$CONSOLE:ONLY
' Verification (2026-11-30): arrays declared by an enum (spec language/enums, "An array declared by an enum",
' "REDIM keeps an array's enums", "An array parameter declared by an enum" and "A plain array parameter takes
' numbers"), with an enum that has a negative value and a gap.
ENUM Side
    None
    Union
    Rebel
END ENUM
ENUM Phase
    Start
    Turn
END ENUM
ENUM Odd
    Low = -2
    Zero = 0
    High = 5
END ENUM
DIM cash(Side) AS LONG, s AS Side
cash(Side.Union) = 500
PRINT cash(Side.Union); LBOUND(cash); UBOUND(cash)
DIM losses(Side, 1 TO 12) AS LONG
losses(Side.Rebel, 3) = 40
PRINT losses(Side.Rebel, 3); LBOUND(losses, 2); UBOUND(losses, 2)
FOR EACH s IN Side: cash(s) = 100: NEXT
PRINT cash(Side.None); cash(Side.Union); cash(Side.Rebel)
DIM gaps(Odd) AS INTEGER, o AS Odd
PRINT LBOUND(gaps); UBOUND(gaps)
FOR EACH o IN Odd: gaps(o) = CLNG(o) * 10: NEXT
FOR EACH o IN Odd: PRINT o; gaps(o);: NEXT
PRINT
REDIM r(Side) AS LONG
r(Side.Union) = 5
REDIM _PRESERVE r(Side) AS LONG
PRINT r(Side.Union)
REDIM rl(Side, 1 TO 12) AS LONG
REDIM rl(Side, 1 TO 24) AS LONG
PRINT UBOUND(rl, 2)
DIM other(1 TO 2) AS LONG
_ARRAYCOPY cash(Side.Union TO Side.Rebel) TO other()
PRINT other(1); other(2)
Total cash()
DIM tally(Side, Phase) AS LONG
tally(Side.Rebel, Phase.Turn) = 7
Report tally()
Months losses()
Dump cash()
Grow2 r()
PRINT r(Side.Union)
SYSTEM

SUB Total (a(Side) AS LONG)
    PRINT "Total:"; a(Side.Union)
END SUB

SUB Report (t(Side, Phase) AS LONG)
    PRINT "Report:"; t(Side.Rebel, Phase.Turn)
END SUB

SUB Months (l(Side, LONG) AS LONG)
    PRINT "Months:"; l(Side.Rebel, 3)
END SUB

SUB Dump (a() AS LONG)
    PRINT "Dump:"; a(1)
END SUB

SUB Grow2 (a(Side) AS LONG)
    REDIM _PRESERVE a(Side) AS LONG
    a(Side.Union) = a(Side.Union) + 1
END SUB
