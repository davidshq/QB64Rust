' TEST: typed
' Spec language/string-interpolation: an interpolated string is the joining, left to right, of its text and the
' text of each value, a string as it is and a number through `_TOSTR$` (design 8 of string-interpolation).
' `{{`, `}}` and `""` are single in the text; a string with no braces is one constant.
$EXTENSIONS:INTERPOLATION
n& = 5
s$ = "Ann"
t$ = $"{s$} has {n& + 1} items {{and}} ""more"""
u$ = $"plain"
v$ = $""
