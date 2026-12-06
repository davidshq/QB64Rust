' TEST: check-ok
$EXTENSIONS:ENUM
' Spec language/enums, "CASE ELSE" and "A range covers the rest"; IS with a member; SELECT EVERYCASE.
ENUM Hue
    Red
    Green
    Blue
END ENUM
DIM c AS Hue, d AS Hue
SELECT CASE c
    CASE Hue.Red
    CASE ELSE
END SELECT
SELECT CASE c
    CASE Hue.Red
    CASE Hue.Green TO Hue.Blue
END SELECT
SELECT CASE c
    CASE IS < Hue.Blue
    CASE IS >= Hue.Blue
END SELECT
SELECT EVERYCASE c
    CASE Hue.Red, Hue.Green, Hue.Blue
END SELECT
SELECT CASE c
    CASE d
    CASE ELSE
END SELECT
