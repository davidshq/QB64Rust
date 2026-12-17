' TEST: check-ok
' Spec language/arrays-and-types, "A DIM item with a value" (OpenSpec change declare-with-value): the forms that
' compile where DIMINIT is on.
$EXTENSIONS:DIMINIT, ENUM, COLLECTIONS
TYPE Point
    x AS LONG
    y AS LONG
END TYPE
ENUM Side
    None
    Union
    Rebel
END ENUM
DIM n AS LONG = 5
DIM m% = n * 2
DIM AS LONG a = 1, b = a + 1
DIM s AS STRING * 4 = "ab"
DIM SHARED total AS DOUBLE = 0.5
DIM t$ = "x" + s
DIM p AS Point
DIM q AS Point = p
DIM mine AS Side = Side.Union
DIM names AS LIST OF STRING = ["Ann", "Bo"]
DIM c AS LONG = c + 1
PRINT n; m%; a; b; s; total; t$; q.x; mine; names.Count; c

SUB Show (v AS LONG)
    DIM w AS LONG = v + 1
    PRINT w
END SUB
