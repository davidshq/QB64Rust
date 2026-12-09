' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "A constant of an enum with a suffix": the error is at the name that has the suffix.
ENUM Hue
    Red
    Green
END ENUM
CONST Default = Hue.Green
CONST Other = Default%
CONST Second% = Default
CONST Third% = Hue.Red
DIM c AS Hue
c = Default%
