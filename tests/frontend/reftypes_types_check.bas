' TEST: check-ok
' Spec language/shared-records, scenarios "Two types that name each other" and "A field of every kind", and
' where a type OR NOTHING and a list of a shared record type may stand.
$EXTENSIONS:REFTYPES, COLLECTIONS, ENUM
TYPE Order
    destination AS City OR NOTHING
    days AS LONG
END TYPE
REF TYPE City
    name AS STRING
    code AS STRING * 2
    place AS Position
    roads AS LIST OF City
    owner AS Side
    army AS Army OR NOTHING
    terrain AS Land
    AS LONG cash, men
END TYPE
REF TYPE Army
    location AS City
    next AS Army OR NOTHING
END TYPE
REF TYPE Side
    name AS STRING
END TYPE
TYPE Position
    x AS SINGLE
    y AS SINGLE
END TYPE
ENUM Land
    Plain
    Hill
END ENUM

DIM a AS Army OR NOTHING
DIM SHARED capital AS City OR NOTHING
DIM cities AS LIST OF City
DIM byName AS MAP OF STRING TO City
DIM slots(40) AS City OR NOTHING
DIM o AS Order
PRINT cities.Count
