' TEST: check-fail
' Spec language/collections, "What may be an item" ("A fixed-length string", "A bit") and "What may be a key"
' ("A float as a key", and a key that is a string of fixed length, a record or a list).
$EXTENSIONS:COLLECTIONS
TYPE Person
    age AS LONG
END TYPE
DIM codes AS LIST OF STRING * 4
DIM flags AS LIST OF _BIT
DIM m AS MAP OF SINGLE TO LONG
DIM f AS MAP OF STRING * 2 TO LONG
DIM p AS MAP OF Person TO LONG
DIM q AS MAP OF LIST OF LONG TO LONG
DIM r AS MAP OF _BIT TO LONG
