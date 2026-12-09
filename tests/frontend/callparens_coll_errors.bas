' TEST: check-fail
' Spec language/collections, "An operation statement takes parentheses where CALLPARENS is on": an operation
' written as a statement without its parentheses is an error that shows the statement as it is to be written,
' also through an item.
$EXTENSIONS:COLLECTIONS, CALLPARENS
DIM names AS LIST OF STRING
DIM grid AS LIST OF LIST OF LONG
names.Add "Ann"
names.Insert 0, "Bea"
grid[0].Add 5
