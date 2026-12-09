' TEST: check-ok
' Spec language/collections, "An operation statement takes parentheses where CALLPARENS is on": operations as
' statements with their arguments in parentheses, also through an item, and with none, with `()` or without.
' An operation used for its value is not changed.
$EXTENSIONS:COLLECTIONS, CALLPARENS
DIM names AS LIST OF STRING
DIM grid AS LIST OF LIST OF LONG
names.Add("Ann")
names.Insert(0, "Bea")
grid.Add([1, 2])
grid[0].Add(5)
PRINT names.Count; grid[0].Count
names.Clear()
names.Clear
