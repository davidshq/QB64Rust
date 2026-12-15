' TEST: check-fail
' Spec language/collections, "A FUNCTION's result written with RETURNS": "A suffix and RETURNS"; "An operation is used on a
' place": "An operation on a result" (design D10 of lists-and-maps). Also a member and an item of a result, a
' dotted name after such a FUNCTION's name, which is no plain variable, a result read where no whole value is
' taken, and a record result passed to a SUB.
$EXTENSIONS:COLLECTIONS
TYPE Pt
    x AS LONG
END TYPE
PRINT Pair("x", "y").Count
PRINT Origin.x
PRINT Pair.Count
PRINT Origin().x
PRINT Pair("x", "y")[0]
Pair("x", "y").Add "z"
PRINT Pair("x", "y")
n = Origin + 1
Move Origin
SYSTEM

FUNCTION Twice& (n AS LONG) RETURNS LONG
    Twice& = n * 2
END FUNCTION

FUNCTION Pair (a AS STRING, b AS STRING) RETURNS LIST OF STRING
    Pair.Add a
    Pair.Add b
END FUNCTION

FUNCTION Origin RETURNS Pt
    Origin.x = 3
END FUNCTION

SUB Move (p AS Pt)
    p.x = p.x + 1
END SUB
