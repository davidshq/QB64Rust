' TEST: check-fail
' Spec language/collections, "The LIST and MAP types": "OF is missing" and "A map without TO" give errors that
' show the form to write; design D2 of lists-and-maps refuses the leading form `DIM AS LIST OF type name`.
$EXTENSIONS:COLLECTIONS
DIM names AS LIST STRING
DIM ages AS MAP OF STRING
DIM AS LIST OF STRING b
DIM keys AS MAP STRING TO LONG
