' TEST: check-fail
' Spec language/arrays-and-types, "Where a DIM value is refused" (OpenSpec change declare-with-value): a value on
' an array, also in STATIC, on a name with no type written, in COMMON, in REDIM and in SHARED; and a value of the
' wrong kind, refused as the assignment would refuse it. A STATIC scalar takes a value (Q16 of the language
' specification): verification\v93_c1_static_values.
$EXTENSIONS:DIMINIT
DIM a(3) AS LONG = 0
DIM n = 5
COMMON c AS LONG = 1
REDIM r(2) AS LONG = 0
DIM k AS LONG = "text"
DIM SHARED g AS LONG

SUB Count
    STATIC calls(2) AS LONG = 0
END SUB

SUB Uses
    SHARED g AS LONG = 2
END SUB
