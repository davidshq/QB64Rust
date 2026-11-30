' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "No such value at compile time", "A number with a fraction", a string constant that names no
' member, ENUMNAME$ of a number, ENUMVALID of a float or of no enum, and the conversion's argument count.
ENUM Hue
    Red
    Green
END ENUM
DIM c AS Hue, x AS SINGLE, n AS LONG
c = Hue(99)
c = Hue(1.5)
c = Hue(x)
c = Hue("Pink")
s$ = ENUMNAME$(n)
IF ENUMVALID(Hue, x) THEN PRINT
IF ENUMVALID(Nothing, 1) THEN PRINT
c = Hue(1, 2)
