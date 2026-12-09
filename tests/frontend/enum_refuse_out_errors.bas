' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "A value of another type is refused": an enum's value where a number or a string is
' expected, one line per place of the requirement's list.
ENUM Hue
    Red
    Green
END ENUM
DIM c AS Hue, n AS LONG, s AS STRING
' assignment, declared and not
n = c
s = Hue.Red
undeclared = Hue.Red
' argument
Count c
' arithmetic
n = Hue.Red + 1
n = -c
' logical operator
n = c AND 1
n = NOT c
' string concatenation
s = "x" + c
' PRINT USING and WRITE
PRINT USING "##"; c
WRITE #1, c
' a condition
IF c THEN PRINT
' a built-in's argument
PRINT ABS(c)
' a type whose name takes "an" in the message
DIM i AS INTEGER: i = Hue.Red
' a constant of the enum in another CONST's arithmetic; alone it is the enum's value
CONST Default = Hue.Green
CONST Other = Default
c = Other
CONST Bad = Default * 10 + 1
CONST Bad2 = Hue.Red * 10
CONST Bad3 = ABS(Default)
DIM fixed AS STRING * Default
TYPE Row
    cells(Default) AS LONG
END TYPE
TYPE Marks
    marks(Hue.Red) AS LONG
END TYPE
' CALL ABSOLUTE's argument
CALL ABSOLUTE(Hue.Red, 0)

SUB Count (k AS LONG)
END SUB
