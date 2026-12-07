' TEST: check-ok
' Spec language/collections, "LIST is a name where the feature is on": with COLLECTIONS on, a SUB may be named
' List, and `List 5` calls it.
$EXTENSIONS:COLLECTIONS
List 5
SUB List (n AS LONG)
    PRINT n
END SUB
