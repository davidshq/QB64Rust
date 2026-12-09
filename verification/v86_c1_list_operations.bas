$EXTENSIONS:COLLECTIONS, CALLPARENS
$CONSOLE:ONLY
' Verification (2026-12-08): the operations of a list and a map written as statements with their arguments in
' parentheses (OpenSpec change call-parens, spec language/collections "An operation statement takes parentheses
' where CALLPARENS is on"), also through an item, and with no argument with `()` and without. QB64pe rejects the
' $EXTENSIONS line and has no lists, so this program is judged by tests\verification\diverged, reviewed against
' the spec (no twin).
DIM names AS LIST OF STRING
DIM grid AS LIST OF LIST OF LONG
DIM ages AS MAP OF STRING TO LONG
names.Add("Ann")
names.Insert(0, "Bea")
PRINT names[0]; " "; names[1]; names.Count
grid.Add([1, 2])
grid[0].Add(5)
PRINT grid[0].Count; grid[0][2]
ages["Ann"] = 30
ages["Bea"] = 40
ages.Remove("Ann")
PRINT ages.Count; ages.Has("Ann"); ages["Bea"]
names.Clear()
PRINT names.Count
names.Add("Cy")
names.Clear
PRINT names.Count
SYSTEM
