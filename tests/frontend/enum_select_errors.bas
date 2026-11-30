' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "A SELECT CASE over an enum names every member": one member missed, an item that is no
' constant, a member added later; and a CASE of another enum or a number.
ENUM Hue
    Red
    Green
    Blue
    Violet
END ENUM
ENUM Fruit
    Apple
END ENUM
DIM c AS Hue, d AS Hue
SELECT CASE c
    CASE Hue.Red
    CASE Hue.Green
END SELECT
SELECT CASE c
    CASE Hue.Red, d
END SELECT
SELECT CASE c
    CASE Hue.Red
    CASE Hue.Green, Hue.Blue
END SELECT
SELECT CASE c
    CASE Fruit.Apple
    CASE ELSE
END SELECT
SELECT CASE c
    CASE 1
    CASE ELSE
END SELECT
