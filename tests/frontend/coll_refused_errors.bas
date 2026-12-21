' TEST: check-fail
' Spec language/collections, "What a list or a map is refused for": a whole list in arithmetic, in a
' comparison ("A comparison"), in PRINT ("PRINT of a list"), WRITE, INPUT, READ, GET and PUT, as a CONST, in
' COMMON, in _MEM, VARPTR and LEN ("LEN"), and as an argument of a built-in (design D11 of lists-and-maps).
$EXTENSIONS:COLLECTIONS
DIM names AS LIST OF STRING
DIM a AS LIST OF LONG
DIM b AS LIST OF LONG
DIM m AS _MEM
x = a + 1
y = -a
IF a = b THEN PRINT "same"
IF a <> b THEN PRINT "other"
PRINT names
WRITE names
INPUT names
READ names
GET #1, , names
PUT #1, , names
CONST c = names
COMMON SHARED names
m = _MEM(names)
v = VARPTR(names)
PRINT LEN(names)
PRINT UCASE$(names)
PRINT ABS(a)
PRINT STR$(a)
' A map, as a whole.
DIM ages AS MAP OF STRING TO LONG
DIM ages2 AS MAP OF STRING TO LONG
PRINT ages
IF ages = ages2 THEN PRINT "same"
PRINT LEN(ages)
z = ages * 2
' An array of lists, whose bytes _ARRAYCOPY would copy.
DIM la(3) AS LIST OF LONG, lb(3) AS LIST OF LONG
_ARRAYCOPY la() TO lb()
