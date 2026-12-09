' TEST: check-fail
' Spec language/collections, "A collection in a TYPE": a record that holds a list or a map, in itself or in a
' member, is refused wherever its bytes are taken: GET, PUT ("PUT of such a record"), LEN, _MEM ("_MEM of
' such a record"), VARPTR, COMMON and FIELD (design D3 and D4 of lists-and-maps).
$EXTENSIONS:COLLECTIONS
TYPE Team
    nm AS STRING * 8
    members AS LIST OF STRING
END TYPE
TYPE Club
    id AS LONG
    t AS Team
END TYPE
TYPE Index
    words AS MAP OF STRING TO LONG
END TYPE
DIM t AS Team
DIM c AS Club
DIM x AS Index
DIM ts(3) AS Team
DIM m AS _MEM
PUT #1, , t
GET #1, , t
PUT #1, , c
GET #1, , x
PUT #1, , ts()
PRINT LEN(t)
PRINT LEN(c)
m = _MEM(t)
m = _MEM(x)
m = _MEM(ts())
v = VARPTR(t)
v = VARPTR(c)
COMMON SHARED t
FIELD #1, 8 AS t
