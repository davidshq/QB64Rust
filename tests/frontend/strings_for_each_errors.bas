' TEST: check-fail
' Spec language/unicode-strings, "The variable of a loop over a string": "A variable too small" and "A string
' variable" (design D4 of utf8-strings); also a _BYTE, a record and an enum variable, and a number after IN.
$EXTENSIONS:COLLECTIONS, ENUM
TYPE Pair
    a AS LONG
END TYPE
ENUM Hue
    Red
END ENUM
DIM i AS INTEGER, b AS _BYTE, ch$, p AS Pair, h AS Hue, s$
FOR EACH i IN s$
NEXT
FOR EACH ch$ IN s$
NEXT
FOR EACH b IN "ab"
NEXT
FOR EACH p IN s$
NEXT
FOR EACH h IN s$
NEXT
FOR EACH c& IN 5
NEXT
