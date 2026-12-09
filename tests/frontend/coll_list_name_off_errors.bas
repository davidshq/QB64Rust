' TEST: check-fail
' Spec language/collections, "LIST is a name where the feature is on": with no $EXTENSIONS line `LIST` stays
' QB64pe's reserved word (`verification\v85_c1`, `v85_c2`).
list = 3
TYPE List
    x AS LONG
END TYPE
LIST
