' TEST: check-ok
' Spec compiler/extensions, "Named features and groups", scenario "The group turns copied arguments and BYREF
' on": the group QB64RUST holds PARAMS.
$EXTENSIONS:QB64RUST
n& = 1
Bump(BYREF n&)
PRINT n&

SUB Bump (BYREF n AS LONG)
    n = n + 1
END SUB
