' TEST: check-fail
' Spec language/control-flow, "A FOR EACH line that declares its variable" (OpenSpec change next-declarations).
$EXTENSIONS:COLLECTIONS,ENUM,DIMINIT
ENUM Hue
    Red
    Green
END ENUM
DIM names AS LIST OF STRING
DIM taken AS LONG
FOR EACH n AS LONG IN [3, 1, 2]
    PRINT n
NEXT
PRINT n
DIM n AS LONG
FOR EACH n AS LONG IN names
NEXT
FOR EACH h AS LONG IN Hue
NEXT
FOR EACH taken AS LONG IN [1]
NEXT
FOR EACH s$ AS STRING IN names
NEXT
FOR EACH r.v AS STRING IN names
NEXT
FOR EACH c AS INTEGER IN "abc"
NEXT
FOR EACH m AS LONG IN [1]
NEXT names
FOR EACH bad AS Missing IN names
NEXT
FOR EACH q AS LONG
NEXT
' A bad source still declares the variable: the body's use is no error.
FOR EACH w AS LONG IN taken
    PRINT w
NEXT
