' TEST: check-ok
' Spec language/procedures, "A SUB call with parentheses": a SUB of a DECLARE LIBRARY block is called with its
' arguments in parentheses where CALLPARENS is on.
$EXTENSIONS:CALLPARENS
DECLARE LIBRARY
    SUB srand (BYVAL seed AS _UNSIGNED LONG)
END DECLARE
srand(7)
CALL srand(8)
