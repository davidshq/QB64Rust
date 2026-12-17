' TEST: check-ok
' Spec compiler/extensions, "Named features and groups", scenario "The group turns interpolated strings on":
' the group QB64RUST holds INTERPOLATION.
$EXTENSIONS:QB64RUST
n = 5: PRINT $"n is {n}"
