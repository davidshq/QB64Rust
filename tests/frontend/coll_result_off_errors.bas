' TEST: check-fail
' Spec language/collections, "A FUNCTION's result written with AS": "With the feature off" (design D10 of
' lists-and-maps): with no $EXTENSIONS line, AS after a FUNCTION's parameter list fails at AS, as before.
FUNCTION Twice (n AS LONG) AS LONG
    Twice = n * 2
END FUNCTION
