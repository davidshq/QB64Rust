' TEST: check-fail
' Spec language/string-interpolation, "The text of a value in an interpolated string": a record and a list are
' no number and no string, each an error at it with the error of a value of its kind; an interpolated string is
' no `CONST`; an error inside the braces is the expression's own, at its column. An enum's value is written as its
' member's name (Q19 of the language specification): verification\v95_d1_interp_enum.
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
PRINT $"{c}" + 1
CONST Greeting = $"hi"
PRINT $"{1 + "x"}"
