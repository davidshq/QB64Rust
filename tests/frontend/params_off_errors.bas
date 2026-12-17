' TEST: check-fail
' Spec language/procedures, "BYREF parameters and arguments", scenario "With the extension off": with no
' $EXTENSIONS line, BYREF in a header and before an argument is read as before this change, a name, and the
' compile fails as it did.
n& = 1
Bump BYREF n&

SUB Bump (BYREF x AS LONG)
    x = x + 1
END SUB
