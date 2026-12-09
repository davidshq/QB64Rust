' TEST: check-fail
' Spec language/collections, "A collection variable's name": "A suffix" and "A scalar of the same name". Design D4
' of lists-and-maps: no list in COMMON, and none as a `_DEFINE` type.
$EXTENSIONS:COLLECTIONS
DIM names$ AS LIST OF STRING
DIM ages AS LIST OF LONG
DIM ages AS LONG
COMMON shared1 AS LIST OF LONG
_DEFINE A-C AS LIST OF LONG
