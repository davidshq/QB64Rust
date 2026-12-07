' TEST: check-fail
' Spec language/collections, "A list and an array": "A static array", and the other arrays ToArray and FromArray
' refuse: elements of another type, two dimensions, an array without empty parentheses, no argument and two, and
' an element, and a 2-dimension array passed to a parameter that ToArray takes (task 3.5 of lists-and-maps).
$EXTENSIONS:COLLECTIONS
DIM l AS LIST OF LONG
DIM s(3) AS LONG
DIM d(3) AS DOUBLE
REDIM two(2, 2) AS LONG
REDIM r(3) AS LONG
l.ToArray s()
l.FromArray d()
l.ToArray two()
l.FromArray r
l.ToArray
l.ToArray r(), r()
l.FromArray r(1)
Fill two()

SUB Fill (x() AS LONG)
    DIM t AS LIST OF LONG
    t.ToArray x()
END SUB
