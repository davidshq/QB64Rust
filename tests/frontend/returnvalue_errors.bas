' TEST: check-fail
' Spec language/procedures, where RETURNVALUE is on: a bare RETURN in a FUNCTION and a value in a SUB; a count of
' values or of targets other than the header's; a call with several results inside an expression or as a
' statement; an assignment to the name of such a FUNCTION; a right side that is no FUNCTION with several results.
$EXTENSIONS:RETURNVALUE
a& = 0: b& = 0: c& = 0
a&, b&, c& = DivMod(17, 5)
PRINT DivMod(17, 5)
t& = DivMod(17, 5) + 1
DivMod 17, 5
a&, b& = Bump&(1)

FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
    IF a = 0 THEN RETURN a \ b
    IF a = 1 THEN RETURN
    IF a = 2 THEN DivMod = 1
    RETURN a \ b, a MOD b
END FUNCTION

FUNCTION Bump& (n AS LONG)
    IF n = 0 THEN RETURN
    RETURN n + 1
END FUNCTION

SUB Show
    RETURN 5
END SUB
