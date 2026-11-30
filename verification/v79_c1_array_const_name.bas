$CONSOLE:ONLY
' Verification (2026-11-29, the community programs): an array may have a constant's name, as aKFrameWork's
' CONST aKLabel = 0 and REDIM SHARED aKLabel(1) AS aKlabelType (24 programs of the community check). The name
' alone is the constant, and the name with parentheses the array: in the main module and in a SUB, with
' REDIM _PRESERVE, ERASE and a whole array passed as k(), and with the CONST after the array's DIM.
TYPE lt
    v AS INTEGER
END TYPE
CONST kL = 3, kB = 1
REDIM SHARED kL(1) AS lt
kL(1).v = 9
PRINT kL; kB; kL(1).v
REDIM _PRESERVE kL(kL) AS lt
kL(3).v = 4
PRINT kL(1).v; kL(3).v
show

DIM a(2)
a(1) = 7
CONST a = 5
PRINT a; a(1)

CONST k = 2
DIM k(k) AS LONG
k(2) = 8
total k()
ERASE k
PRINT k(2); k
SYSTEM

SUB show
    PRINT kL; kL(1).v
END SUB

SUB total (x() AS LONG)
    PRINT x(2) + k
END SUB
