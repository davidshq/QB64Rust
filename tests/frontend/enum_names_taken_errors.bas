' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "The words of the feature are reserved where it is on", as an array's and a procedure's
' name; "An enum belongs to the whole program" for a label; "REDIM keeps an array's enums" for a parameter that
' names its enum.
ENUM Hue
    Red
    Green
END ENUM
DIM enumvalid(5)
Hue:
PRINT 1
REDIM a(Hue) AS LONG
Grow a()

SUB enumname (x)
END SUB

SUB Grow (b(Hue) AS LONG)
    REDIM b(1 TO 12) AS LONG
END SUB
