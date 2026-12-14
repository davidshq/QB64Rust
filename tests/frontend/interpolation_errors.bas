' TEST: check-fail
' Spec language/string-interpolation, "The text of a value in an interpolated string": a record, a list and an
' enum's value are no number and no string, each an error at it with the error of a value of its kind; an
' interpolated string is no `CONST`; an error inside the braces is the expression's own, at its column.
$EXTENSIONS:INTERPOLATION, COLLECTIONS, ENUM
TYPE Point
    x AS LONG
END TYPE
ENUM Hue
    Red
END ENUM
DIM p AS Point, names AS LIST OF STRING, c AS Hue
PRINT $"{p}"
PRINT $"{names}"
PRINT $"{c}"
CONST Greeting = $"hi"
PRINT $"{1 + "x"}"
