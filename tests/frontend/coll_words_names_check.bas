' TEST: check-ok
' Spec language/collections, "LIST, MAP and OF are not reserved": with COLLECTIONS on, MAP and OF are ordinary
' names everywhere but after `AS`: an array named map, a variable named of, a TYPE named Map, a SUB named Add.
$EXTENSIONS:COLLECTIONS
TYPE Map
    x AS LONG
END TYPE
DIM map(40, 40) AS INTEGER
DIM a AS Map
of = 1
map(1, 2) = 3 + of
a.x = map(1, 2)
Add 3
PRINT a.x
SUB Add (n AS LONG)
    PRINT n
END SUB
