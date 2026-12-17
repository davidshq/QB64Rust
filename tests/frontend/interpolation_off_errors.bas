' TEST: check-fail
' Spec language/string-interpolation, "With the extension off": with no `$EXTENSIONS` line `$"…"` is the error
' a `$` that belongs to no name was before the change, at the `$`, and a `:` in its braces ends no statement.
n = 5
PRINT $"n is {n}"
PRINT $"{a:b}"; 1
x$ = $"a" + "b"
