' TEST: check-fail
' Spec language/procedures, "BYREF parameters and arguments", "What a BYREF argument may be" and "The header
' and the call agree on BYREF": a number, an expression, a value in parentheses and a variable of another type
' as a BYREF argument; the marker missing at the call; the marker where the parameter has none, also before an
' argument of a built-in; BYVAL in a BASIC header; an array parameter's argument; BYREF before a minus; names
' that begin with byref.
$EXTENSIONS:PARAMS
TYPE Point
    x AS LONG
END TYPE
DIM q AS Point
DIM v&(1 TO 3)
n& = 1: k% = 2
Bump BYREF 5
Bump BYREF n& + 1
Bump BYREF k%
Bump n&
Show BYREF n&
PRINT LEN(BYREF n&)
Fill v&()
Fill BYREF k%
Move BYREF (q)
Bump BYREF -1
Bump byrefs&
Bump byref&
Move BYREF(q)

SUB Bump (BYREF x AS LONG)
    x = x + 1
END SUB

SUB Show (x AS LONG)
    PRINT x
END SUB

SUB Fill (BYREF a() AS LONG)
    a(1) = 7
END SUB

SUB Move (BYREF p AS Point)
    p.x = 1
END SUB

SUB Bad (BYVAL x AS LONG)
END SUB
