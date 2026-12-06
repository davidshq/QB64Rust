' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "A value of another type is refused": a value of another enum where an enum is expected,
' one line per place of the requirement's list.
ENUM Hue
    Red
    Green
END ENUM
ENUM Fruit
    Apple
    Pear
END ENUM
DIM c AS Hue, f AS Fruit
' assignment
c = Fruit.Apple
' argument
Brush Fruit.Apple
' argument by reference
Brush f
' comparison
IF c = Fruit.Apple THEN PRINT
' SWAP
SWAP c, f
' CONST into a variable of another enum
CONST Fav = Fruit.Pear
c = Fav

SUB Brush (h AS Hue)
END SUB
