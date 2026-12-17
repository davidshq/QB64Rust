' TEST: check-fail
' Spec language/procedures, "RETURN with a value in a FUNCTION", scenario "With the extension off", and "A
' FUNCTION header with RETURNS": with no $EXTENSIONS line, RETURN 5 in a FUNCTION is the error it was before
' RETURNVALUE, and RETURNS after a header is the syntax error it was; q, r = f(1) is no statement.
PRINT Five%
q = 0: r = 0
q, r = Five%

FUNCTION Five%
    RETURN 5
END FUNCTION

FUNCTION Twice (n AS LONG) RETURNS LONG
END FUNCTION
