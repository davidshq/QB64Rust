' TEST: check-fail
' Spec language/shared-records: the errors of "The REF TYPE block", "A field that must refer to a record" (two
' types of which neither can be made first), "A reference that may be NOTHING" and "Where a shared record type may
' stand".
$EXTENSIONS:REFTYPES, COLLECTIONS, ENUM
REF TYPE City
    army AS Army
END TYPE
REF TYPE Army
    location AS City
END TYPE
REF TYPE Node
    next AS Node
END TYPE
REF TYPE Side
    scores(10) AS LONG
END TYPE
REF TYPE Twice
    a AS LONG
    a AS STRING
END TYPE
REF TYPE Small
    b AS _BIT
END TYPE
REF TYPE Side
    n AS LONG
END TYPE
REF TYPE Hue
    n AS LONG
END TYPE
REF TYPE Both
    n AS LONG
END TYPE
TYPE Both
    n AS LONG
END TYPE
REF TYPE Print
    n AS LONG
END TYPE
ENUM Hue
    Red
END ENUM
TYPE Order
    destination AS City
END TYPE

DIM c AS City
DIM cities(40) AS City
DIM n AS LONG OR NOTHING
DIM m AS MAP OF City TO LONG
DIM a AS Army OR NOTHING
FOR a = 1 TO 2
NEXT
INPUT a
