' TEST: typed
$EXTENSIONS:ENUM
' Spec language/enums, "Member values": counting on after a value, an earlier member in a value, a whole power.
ENUM Hue
    Red
    Green
    Blue = 10
    Violet
END ENUM
ENUM Level
    Low
    High = Low + 16
    Higher
    Eight = 2 ^ 3
    Mask = &HF0
    Neg = -(High * 2)
END ENUM
DIM c AS Hue, l AS Level
c = Hue.Violet
l = Level.Neg
