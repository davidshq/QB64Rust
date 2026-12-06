' TEST: check-fail
$EXTENSIONS:ENUM
' Spec language/enums, "A variable of another type" and "NEXT with another variable" (the error `FOR c = 1 TO 2:
' NEXT d` gives); and a name after IN that is no enum.
ENUM Hue
    Red
END ENUM
ENUM Fruit
    Apple
END ENUM
DIM c AS Hue, d AS Hue, n AS LONG, f AS Fruit
FOR EACH n IN Hue: NEXT
FOR EACH f IN Hue: NEXT
FOR EACH c IN Hue: NEXT d
FOR n = 1 TO 2: NEXT d
FOR EACH c IN Nothing: NEXT
' a type whose name takes "an" in the message
DIM k AS INTEGER: FOR EACH k IN Hue: NEXT
