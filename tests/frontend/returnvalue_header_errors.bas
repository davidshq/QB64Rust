' TEST: check-fail
' Spec language/procedures, "A FUNCTION header with RETURNS" and "The results of a FUNCTION are its variables":
' a result without a name, a list of one result, a result named as a parameter, a suffix beside RETURNS, a SUB with
' results, and two results of one name. Spec language/collections, "A suffix and RETURNS".
$EXTENSIONS:RETURNVALUE

FUNCTION NoNames (a AS LONG, b AS LONG) RETURNS (LONG, LONG)
END FUNCTION

FUNCTION One (a AS LONG) RETURNS (q AS LONG)
END FUNCTION

FUNCTION Twin (a AS LONG) RETURNS (a AS LONG, b AS LONG)
END FUNCTION

FUNCTION Both& (n AS LONG) RETURNS LONG
END FUNCTION

FUNCTION BothList& (n AS LONG) RETURNS (q AS LONG, r AS LONG)
END FUNCTION

SUB Show RETURNS (q AS LONG, r AS LONG)
END SUB

FUNCTION Dup RETURNS (a AS LONG, a AS LONG)
END FUNCTION
