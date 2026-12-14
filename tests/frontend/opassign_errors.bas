' TEST: check-fail
' Spec language/compound-assignment, "Where a compound assignment is refused" and "Compound assignment": a
' FUNCTION's own name, a constant, a type the operation does not have, the two characters apart, a whole
' array, a MID$ target and an enum's value are each an error at their line.
$EXTENSIONS:OPASSIGN, ENUM
CONST Limit = 5
DIM a(3) AS LONG
Limit += 1
s$ -= "a"
n + = 1
a() += 1
MID$(s$, 1, 1) += "x"
n -= "b"
ENUM Hue
    Red
    Green
END ENUM
DIM c AS Hue, e(3) AS Hue
c += 1
e(i) += 1

FUNCTION Total&
    Total& += 1
END FUNCTION
