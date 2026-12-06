' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "The form of the names", "An enum is not named like a reserved word or a built-in" and "An
' enum belongs to the whole program".
ENUM Suffix
    Red%
END ENUM
ENUM Again
    Red
    Green
    Red
END ENUM
ENUM Color
    Black
END ENUM
ENUM Print
    Black
END ENUM
TYPE Hue
    x AS LONG
END TYPE
ENUM Hue
    Red
END ENUM
ENUM Side
    None
END ENUM
TYPE Side
    x AS LONG
END TYPE
ENUM Fruit
    Apple
END ENUM
ENUM Fruit
    Pear
END ENUM
ENUM Phase
    Start
    Next
    Stop
END ENUM
fruit = 3
fruit$ = "x"
CONST Phase = 2
SUB fruit.peel
END SUB
p = Phase.Next
x = Phase.Later
