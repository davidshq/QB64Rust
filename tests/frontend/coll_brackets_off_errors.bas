' TEST: check-fail
' Spec language/collections, "Brackets with the feature off": with no $EXTENSIONS line, square brackets after a
' name, in a target and alone are errors that name `$EXTENSIONS:COLLECTIONS`.
DIM a(3) AS LONG
PRINT a[0]
a[1] = 2
x = [1, 2]
