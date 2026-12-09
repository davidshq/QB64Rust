' TEST: check-fail
' Spec language/procedures, "A call without parentheses where they are required": where CALLPARENS is on, a call
' of a SUB whose arguments are not all inside one pair of parentheses is an error that shows the call as it is
' to be written, and only `(…)` when its arguments cannot be read.
$EXTENSIONS:CALLPARENS
DIM n AS LONG
Show 3, 4
Show (3), 4
Bump (n) + 1
Bump n
Show 3,

SUB Show (a AS LONG, b AS LONG)
    PRINT a + b
END SUB

SUB Bump (x AS LONG)
    x = x + 1
END SUB
