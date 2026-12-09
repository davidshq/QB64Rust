' TEST: check-fail
' Spec language/collections, "A map's values by key" ("A key of another type"), "A map's operations" and "An
' operation is used on a place" (task 4.2 of lists-and-maps): a key of another type in an item, in Has and in
' Remove; the wrong number of arguments; Keys and Values where no list is taken, into a list of another type,
' and as a target; a member of a value that is no record.
$EXTENSIONS:COLLECTIONS
DIM ages AS MAP OF STRING TO LONG
DIM k AS LIST OF LONG
DIM x AS LONG
ages[3] = 1
PRINT ages[3]
PRINT ages.Has(3)
ages.Remove 3
PRINT ages.Has()
ages.Remove "a", "b"
x = ages.Keys
PRINT ages.Values
k = ages.Keys
ages.Keys = k
ages["a"].Add 1
