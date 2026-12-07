' TEST: check-fail
' Design D16 of lists-and-maps: a map literal waits; the parser refuses `:` inside brackets.
$EXTENSIONS:COLLECTIONS
DIM ages AS MAP OF STRING TO LONG
ages = ["Ann": 30]
