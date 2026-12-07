' TEST: check-fail
' Spec language/collections, "A list literal": "A value of another type"; "Where a list literal may stand": "No
' list type known", "A literal to a map"; and a map literal, which waits (design D16 of lists-and-maps).
$EXTENSIONS:COLLECTIONS
DIM names AS LIST OF STRING
DIM nums AS LIST OF LONG
DIM ages AS MAP OF STRING TO LONG
names = ["Ann", 3]
PRINT [1, 2]
ages = ["Ann", "Bob"]
nums = ["a"]
x = [1] + 2
CONST c = [1]
