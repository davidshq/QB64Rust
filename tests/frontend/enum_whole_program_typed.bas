' TEST: typed
$EXTENSIONS:ENUM
' Spec language/enums, "Above its block", "A new variable" and "Two enums with one member name"; and "The bare name
' is free": `Red` is a variable.
DIM c AS Hue: c = Hue.Red
DIM l AS Light: l = Light.Red
IF c = Hue.Red THEN PRINT "red"
Red = 3: PRINT Red
ENUM Hue
    Red
    Green
END ENUM
ENUM Light
    Off
    Red
END ENUM
