$CONSOLE:ONLY
$EXTENSIONS:ENUM
ENUM Hue
    Red
    Green
    Blue = 10
END ENUM

DIM c AS Hue, n AS LONG
n = 7
IF ENUMVALID(Hue, n) THEN c = Hue(n) ELSE c = Hue.Red
PRINT c
END
