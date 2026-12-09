' TEST: check-fail
' Spec language/collections, "An item is not every statement's target": an item as the target of INPUT ("INPUT
' into an item"), LINE INPUT, READ, GET, SWAP, LSET, RSET and the MID$ statement, and as a FOR counter (design
' D11 of lists-and-maps).
$EXTENSIONS:COLLECTIONS
DIM names AS LIST OF STRING
DIM nums AS LIST OF LONG
DIM s AS STRING
INPUT names[0]
LINE INPUT names[0]
READ nums[0]
GET #1, , nums[0]
SWAP names[0], s
SWAP s, names[1]
LSET names[0] = "a"
RSET names[0] = "a"
MID$(names[0], 1, 1) = "a"
FOR nums[0] = 1 TO 3
NEXT
