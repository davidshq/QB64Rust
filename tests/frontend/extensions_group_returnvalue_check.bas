' TEST: check-ok
' Spec compiler/extensions, "Named features and groups", scenario "The group turns RETURN with a value on":
' the group QB64RUST holds RETURNVALUE.
$EXTENSIONS:QB64RUST
PRINT Two%

FUNCTION Two%
    RETURN 2
END FUNCTION
