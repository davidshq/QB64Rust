$EXTENSIONS:ENUM
$CONSOLE:ONLY
' Verification (2026-11-30): a conversion that fails with no error handler stops the program with error 5 at its
' line (spec language/enums, "No such value at run time").
ENUM Hue
    Red
    Green
END ENUM
DIM c AS Hue, n AS LONG
PRINT "before"
n = 99
c = Hue(n)
PRINT "after"
SYSTEM
