' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "The enum is a type": `_UNSIGNED` before an enum, `* n` after it, an enum in `DECLARE
' LIBRARY`, a FUNCTION's type after `RETURNS` other than an enum or after `AS`, and a FOR variable of an enum.
ENUM Hue
    Red
END ENUM
DIM a AS _UNSIGNED Hue
DIM b AS Hue * 2
DECLARE LIBRARY
    FUNCTION pick& (BYVAL h AS Hue)
END DECLARE
DIM c AS Hue
FOR c = 1 TO 2: NEXT

FUNCTION Twice (n AS LONG) RETURNS LONG
    Twice = n * 2
END FUNCTION

FUNCTION Mix (a AS Hue) AS Hue
END FUNCTION
