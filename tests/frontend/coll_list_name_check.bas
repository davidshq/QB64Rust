' TEST: check-ok
' Spec language/collections, "LIST, MAP and OF are not reserved", "LIST is a name where the feature is on": with
' COLLECTIONS on, `list` names a variable, an array, a TYPE and a CONST, and `KEY LIST` still works.
$EXTENSIONS:COLLECTIONS
TYPE List
    x AS LONG
END TYPE
CONST list2 = 2
DIM a AS List
DIM list(3) AS LONG
DIM items AS LIST OF LONG
list = 3
list(1) = list + list2
a.x = list(1)
KEY LIST
