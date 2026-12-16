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
' A string in braces is copied where it stands (`Convert Copy`); a literal is not. An interpolated string is an
' argument of a built-in statement read by its template, nested strings in its braces too.
w$ = $"{s$}"
_PRINTSTRING (1, 1), $"{n&}"
_PRINTSTRING (1, 2), $"{"a" + $"{n&}"}", 0
