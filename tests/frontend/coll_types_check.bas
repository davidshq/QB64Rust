' TEST: check-ok
' Spec language/collections, "The LIST and MAP types": "A list and a map" (its declarations), "Nested types" and
' "An unsigned item type"; "What may be an item": a list of records and of enum values; "What may be a key": a
' key of each kind. Declarations only: what is done with them is tested by the verification programs.
$EXTENSIONS:COLLECTIONS, ENUM
TYPE Person
    nm AS STRING
    age AS LONG
END TYPE
ENUM Hue
    Red
    Green
END ENUM
DIM names AS LIST OF STRING
DIM ages AS MAP OF STRING TO LONG
DIM grid AS LIST OF LIST OF LONG
DIM index AS MAP OF STRING TO LIST OF STRING
DIM sizes AS LIST OF _UNSIGNED LONG
DIM people AS LIST OF Person
DIM tints AS LIST OF Hue
DIM b AS MAP OF LONG TO STRING
DIM c AS MAP OF Hue TO STRING
DIM SHARED totals AS MAP OF _INTEGER64 TO DOUBLE
SUB Show
    STATIC seen AS LIST OF STRING
    DIM here AS LIST OF LONG
    SHARED names AS LIST OF STRING
END SUB
