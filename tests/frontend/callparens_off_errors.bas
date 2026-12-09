' TEST: check-fail
' Spec language/procedures, "CALLPARENS where it is off": with the extension off, `Show(3, 4)` is read as before
' this change, a parenthesis after the name starting the first argument, and is refused.
Show(3, 4)

SUB Show (a AS LONG, b AS LONG)
    PRINT a + b
END SUB
