' TEST: check-fail
' Spec language/collections, "Brackets with the feature off": with no $EXTENSIONS line, square brackets after a
' name, in a target, alone, in a built-in statement and as a FOR counter are errors that name
' `$EXTENSIONS:COLLECTIONS`.
DIM a(3) AS LONG
PRINT a[0]
a[1] = 2
x = [1, 2]
PUT #1, , a[0]
FOR a[0] = 1 TO 2
NEXT
