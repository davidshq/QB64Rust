' TEST: check-fail
' Spec language/collections, "A list's items by index" ("A number into a list of strings", "Brackets on what is
' no list or map") and "An item is not every statement's target" (INPUT and SWAP), and a string as an index.
$EXTENSIONS:COLLECTIONS
DIM names AS LIST OF STRING
DIM total AS LONG
names[0] = 3
PRINT total[0]
PRINT names["a"]
INPUT names[0]
SWAP names[0], names[1]
