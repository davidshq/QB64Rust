' TEST: check-fail
' Spec language/collections, "An operation is named after a dot" ("No such operation", "A list's operation on a
' map", "The wrong number of arguments", "A value from a statement operation"), "Adding and removing a list's
' items" ("A value of another type"), "Asking a list" ("A list of records") and "Sorting a list" ("A list of
' lists"); and an operation as a statement, as a target and after CALL.
$EXTENSIONS:COLLECTIONS
TYPE Person
    age AS LONG
END TYPE
DIM names AS LIST OF STRING
DIM ages AS MAP OF STRING TO LONG
DIM people AS LIST OF Person
DIM grid AS LIST OF LIST OF LONG
DIM p AS Person
names.Push "a"
ages.Add 3
names.Insert "a"
n = names.Clear
names.Add 3
PRINT people.Has(p)
grid.Sort
names.Count
names.Count = 3
CALL names.Clear
' A map's Has compares keys, not its values (lists here): only "not supported yet" until maps are built.
DIM rows AS MAP OF STRING TO LIST OF LONG
PRINT rows.Has("a")
