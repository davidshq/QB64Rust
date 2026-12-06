' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "An array declared by an enum" and "REDIM keeps an array's enums": the error scenarios.
ENUM Side
    None
    Union
    Rebel
END ENUM
ENUM Victory
    Month
END ENUM
DIM cash(Side) AS LONG, other(5) AS LONG
' A number as the index, another enum, an enum where numbers index.
cash(1) = 500
cash(Victory.Month) = 500
other(Side.Union) = 1
' _ARRAYCOPY of part of it, by numbers.
_ARRAYCOPY cash(Side.Union TO Side.Rebel) TO other()
_ARRAYCOPY cash(1 TO 2) TO other()
' REDIM with numbers, or another enum, in place of the enum.
REDIM r(Side) AS LONG
REDIM r(1 TO 12) AS LONG
REDIM r(Victory) AS LONG
REDIM losses(Side, 1 TO 12) AS LONG
REDIM losses(Side, 1 TO 24) AS LONG
