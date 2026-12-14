' TEST: check-ok
' Spec compiler/extensions, "Named features and groups", scenario "The group turns compound assignment on":
' the group QB64RUST holds OPASSIGN.
$EXTENSIONS:QB64RUST
n = 1: n += 1
PRINT n
