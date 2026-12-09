' TEST: check-ok
' Spec language/collections, "An operation statement takes parentheses where CALLPARENS is on", scenario
' "CALLPARENS off": with only COLLECTIONS on, an operation statement is written as before.
$EXTENSIONS:COLLECTIONS
DIM names AS LIST OF STRING
names.Add "Ann"
names.Insert 0, "Bea"
names.Clear
