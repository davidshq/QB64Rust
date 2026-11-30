' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "A value of another type is refused": a number or a string where an enum is expected, one
' line per place of the requirement's list.
ENUM Hue
    Red
    Green
END ENUM
DIM c AS Hue, n AS LONG
' assignment
c = 3
c = n
c = "Red"
' argument
Brush 1
Brush n
' comparison
IF c = 1 THEN PRINT
IF 0 <> c THEN PRINT
' SWAP
SWAP c, n
' INPUT and READ
INPUT c
READ c
DATA 1

SUB Brush (h AS Hue)
END SUB
