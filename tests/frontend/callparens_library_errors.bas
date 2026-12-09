' TEST: check-fail
' Spec language/procedures, "A call without parentheses where they are required": a SUB of a DECLARE LIBRARY
' block too.
$EXTENSIONS:CALLPARENS
DECLARE LIBRARY
    SUB srand (BYVAL seed AS _UNSIGNED LONG)
END DECLARE
srand 7
