' TEST: ir
' Spec language/procedures, "Arguments are copies where PARAMS is on" and "BYREF parameters and arguments"
' (OpenSpec change `parameter-passing`, design 5): a number is copied by the call; a string, a record and a list
' go to a hidden parameter that the procedure copies into the variable of the parameter's name, and a whole
' array is allocated with the hidden one's bounds and copied when the hidden one is allocated; a BYREF
' argument is passed by reference. A list's item is passed as a copy that is not stored back.
$EXTENSIONS:PARAMS, COLLECTIONS
TYPE Point
    x AS LONG
END TYPE
DIM q AS Point
DIM nums AS LIST OF LONG
DIM pts AS LIST OF Point
n& = 1: t$ = "hi"
Bump n&
Shout t$
Move q
Fill nums
Move pts[0]
Both n&, BYREF n&
DIM w(1 TO 3) AS STRING
Tag w()

SUB Bump (x AS LONG)
    x = x + 1
END SUB

SUB Shout (s AS STRING)
    s = UCASE$(s)
END SUB

SUB Move (p AS Point)
    p.x = p.x + 1
END SUB

SUB Fill (l AS LIST OF LONG)
    l.Add 7
END SUB

SUB Tag (w() AS STRING)
    w(1) = "x"
END SUB

SUB Both (a AS LONG, BYREF b AS LONG)
    a = a + 1: b = b + 1
END SUB
