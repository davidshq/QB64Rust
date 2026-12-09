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
' A map: another key type, another value type, a list, and an argument of another map type.
DIM ages AS MAP OF STRING TO LONG
DIM byNumber AS MAP OF LONG TO LONG
DIM names AS MAP OF STRING TO STRING
ages = byNumber
ages = names
ages = a
FillMap names
SWAP ages, names
DECLARE LIBRARY
    SUB take (l AS LIST OF LONG)
    SUB takeMap (m AS MAP OF STRING TO LONG)
END DECLARE

SUB Fill (l AS LIST OF LONG)
    l.Add 7
END SUB

SUB FillMap (m AS MAP OF STRING TO LONG)
    m["x"] = 7
END SUB
