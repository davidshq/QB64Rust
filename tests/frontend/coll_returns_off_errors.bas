' TEST: check-fail
' Spec language/collections, "A FUNCTION's result written with RETURNS": "With the feature off" (OpenSpec change
' return-value): with no $EXTENSIONS line, RETURNS after a FUNCTION's parameter list fails at RETURNS.
FUNCTION Twice (n AS LONG) RETURNS LONG
    Twice = n * 2
END FUNCTION
