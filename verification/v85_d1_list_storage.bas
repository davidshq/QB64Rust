$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): lists and maps made and freed in every storage (OpenSpec change lists-and-maps, spec
' language/collections "The LIST and MAP types": "Nested types", "An unsigned item type"; "The life of a
' collection"). Main, DIM SHARED, STATIC and local variables, items of every kind: number, string, enum, record,
' list and map. The SUB runs twice, so its local lists are made and freed twice, and CLEAR empties the rest. QB64pe
' rejects the $EXTENSIONS line, so this program is judged by tests\verification\diverged.
$EXTENSIONS:ENUM
ENUM Hue
    Red
    Green
END ENUM
TYPE Point
    x AS LONG
    label AS STRING
END TYPE
DIM names AS LIST OF STRING
DIM ages AS MAP OF STRING TO LONG
DIM SHARED grid AS LIST OF LIST OF LONG
DIM points AS LIST OF Point
DIM index AS MAP OF STRING TO LIST OF STRING
DIM byHue AS MAP OF Hue TO _FLOAT
DIM sizes AS LIST OF _UNSIGNED LONG
Body
Body
PRINT "main"
CLEAR
PRINT "cleared"
SYSTEM

SUB Body
    DIM l AS LIST OF LONG
    STATIC s AS LIST OF STRING
    DIM m AS MAP OF _INTEGER64 TO LIST OF DOUBLE
    PRINT "sub"
END SUB
