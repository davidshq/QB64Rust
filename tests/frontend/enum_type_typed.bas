' TEST: typed
$EXTENSIONS:ENUM
' Spec language/enums, "The enum is a type" and "What may be done with an enum value": AS in each place, a
' FUNCTION's result, assignment, a parameter by reference and by value, comparison, CONST and SWAP.
ENUM Hue
    Red
    Green
    Blue = 10
END ENUM
TYPE Pixel
    tint AS Hue
    x AS INTEGER
END TYPE
COMMON SHARED kept AS Hue
DIM c AS Hue, d AS Hue, p AS Pixel
REDIM r(3) AS Hue
CONST Default = Hue.Green
c = Hue.Red: d = c
IF d <> Hue.Blue THEN PRINT "ok"
IF c < d OR c >= Hue.Green THEN PRINT "order"
c = Default
p.tint = Hue.Blue
r(1) = p.tint
SWAP c, d
Brush c
Brush (Hue.Blue)
c = Mix(Hue.Red)
PRINT LEN(p)

SUB Brush (h AS Hue)
    STATIC last AS Hue
    SHARED kept AS Hue
    last = h
    kept = last
END SUB

FUNCTION Mix (a AS Hue) RETURNS Hue
    IF a = Hue.Red THEN Mix = Hue.Green ELSE Mix = a
END FUNCTION
