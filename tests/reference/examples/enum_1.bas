$CONSOLE:ONLY
$EXTENSIONS:ENUM
ENUM Hue
    Red
    Green
    Blue = 10
END ENUM

DIM c AS Hue
c = Hue.Green
SELECT CASE c
    CASE Hue.Red: PRINT "stop"
    CASE Hue.Green: PRINT "go"
    CASE Hue.Blue: PRINT "sky"
END SELECT
FOR EACH c IN Hue
    PRINT ENUMNAME$(c); CLNG(c)
NEXT
END
