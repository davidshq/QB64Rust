' TEST: check-fail
' A list and a map as the variable of a counting FOR: an error that names FOR EACH (until 2026-12-18 the compiler
' stopped with an internal error).
$EXTENSIONS:COLLECTIONS
DIM names AS LIST OF LONG
DIM ages AS MAP OF STRING TO LONG
FOR names = 1 TO 2
NEXT
FOR ages = 1 TO 2
NEXT
