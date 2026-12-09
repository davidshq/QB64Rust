' TEST: check-ok
$EXTENSIONS:QB64RUST, !CALLPARENS
' Spec compiler/extensions, "The group without one feature": with `CALLPARENS` off, a SUB is called as in QB64pe.
DIM n AS LONG
Show 3, 4
Bump (n)

SUB Show (a AS LONG, b AS LONG)
    PRINT a + b
END SUB

SUB Bump (x AS LONG)
    x = x + 1
END SUB
