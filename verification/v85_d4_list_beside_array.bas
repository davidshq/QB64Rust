$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): a list and an array of one name (OpenSpec change lists-and-maps, spec
' language/collections "A collection variable's name", "An array of the same name"). An item is written in square
' brackets and an element in parentheses, so the two stand side by side. QB64pe rejects the $EXTENSIONS line, so
' this program is judged by tests\verification\diverged.
DIM names AS LIST OF STRING
DIM names(10) AS LONG
names.Add "a"
names(1) = 5
PRINT names[0]; names(1)
names.ADD "b"
PRINT names.count; UBOUND(names)
SYSTEM
