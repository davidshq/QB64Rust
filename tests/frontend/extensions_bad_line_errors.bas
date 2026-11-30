' TEST: check-fail
' Spec compiler/extensions, "A bad $EXTENSIONS line": a misspelled name, no item, an empty item, no colon.
$EXTENSIONS:ENUMS
$EXTENSIONS:
$EXTENSIONS:ENUM,,QB64RUST
$EXTENSIONS ENUM
PRINT 1
