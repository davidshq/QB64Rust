' TEST: check-fail
' Spec language/compound-assignment, "With the extension off": with no `$EXTENSIONS` line a compound
' assignment is the error it was before the change.
n += 1
DIM a(3) AS LONG
a(1) -= 1
