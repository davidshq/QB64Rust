' TEST: check-fail
' Spec language/collections, "A FUNCTION's result written with RETURNS": "A suffix and AS" and "The old form"
' (OpenSpec change return-value, design decision 4): where COLLECTIONS is on, AS after a FUNCTION's parameter
' list fails, and the message names RETURNS.
$EXTENSIONS:COLLECTIONS
PRINT Twice(4)

FUNCTION Twice (n AS LONG) AS LONG
    Twice = n * 2
END FUNCTION

FUNCTION Thrice& (n AS LONG) AS LONG
    Thrice& = n * 3
END FUNCTION
