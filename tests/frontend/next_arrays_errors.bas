' TEST: check-fail-next
' Fixed and resizable arrays of the edition `next`: `REDIM` only resizes an array that a `DIM name()` or a header with
' `BYREF REDIM name()` declares.
$EXTENSIONS:QB64RUST
'$DYNAMIC
TYPE Point
    x AS LONG
    marks(3) AS LONG
END TYPE
DIM n AS LONG, l AS LIST OF LONG
n = 5
' Declared once.
DIM fixed(3) AS LONG
DIM fixed(3) AS LONG
DIM fixed() AS LONG
COMMON listed() AS LONG
DIM listed(3) AS LONG
' Empty parentheses are no scalar.
DIM c() AS LONG
c = 4
PRINT c
' Only a resizable array.
DIM bounds(n) AS LONG
REDIM bounds(9)
REDIM _PRESERVE fixed(9)
REDIM itmes(5)
REDIM other(5) AS STRING
REDIM typed%(5)
REDIM n(5)
REDIM c(5) AS INTEGER
REDIM c()
REDIM SHARED c(4) AS LONG
REDIM SHARED fresh(4) AS LONG
DIM p AS Point
REDIM p.marks(4)
l.ToArray(bounds())
l.ToArray(c())
' Bounds that two REDIMs give another number of dimensions.
DIM g() AS LONG
REDIM g(1, 2)
REDIM g(1)
g(1) = 2
' Arguments.
DIM u() AS _UNSIGNED LONG, o(3) AS _UNSIGNED LONG
Grow(BYREF fixed())
Grow(BYREF c())
Grow(BYREF u())
Grow(BYREF p.marks())
Grow(c())
Show(o())
Fill(BYREF o())
Fill(BYREF fixed())
Fill(BYREF c())
IF n THEN
    DIM within() AS LONG
    REDIM within(3)
END IF
REDIM within(4)
SYSTEM

SUB Grow (BYREF REDIM x() AS LONG)
    REDIM x(9)
    REDIM c(4)
END SUB

SUB Fill (BYREF x() AS LONG)
    REDIM x(9)
    Grow(BYREF x())
    ERASE x
END SUB

SUB Show (x() AS LONG)
    REDIM x(9)
    STATIC kept(4) AS LONG
    REDIM kept(5)
END SUB

SUB Bad1 (REDIM x() AS LONG)
END SUB

SUB Bad2 (BYREF REDIM x AS LONG)
END SUB
'$STATIC
