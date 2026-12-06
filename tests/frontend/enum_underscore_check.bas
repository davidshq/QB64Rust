' TEST: check-ok
$EXTENSIONS:_ENUM
' Spec compiler/extensions, "Only the underscore words": `enum` is a variable and the block is an enum.
enum = 3
_ENUM Hue
    Red
    Green
END _ENUM
DIM c AS Hue
c = Hue.Green
