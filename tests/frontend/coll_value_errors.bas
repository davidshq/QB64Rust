' TEST: check-fail
' Spec language/collections, "A list and a map are values": "Another item type"; "A collection as an argument":
' "Another type", "A library function"; and the other values a list takes no place of: a number, a list in
' parentheses of another type, SWAP of two list types and of a list and a number (design D3, D8, D11 of
' lists-and-maps).
$EXTENSIONS:COLLECTIONS
DIM a AS LIST OF LONG
DIM b AS LIST OF INTEGER
DIM words AS LIST OF STRING
DIM n AS LONG
b = a
a = 3
a = (b)
Fill words
Fill 5
SWAP a, b
SWAP a, n
DECLARE LIBRARY
    SUB take (l AS LIST OF LONG)
END DECLARE

SUB Fill (l AS LIST OF LONG)
    l.Add 7
END SUB
