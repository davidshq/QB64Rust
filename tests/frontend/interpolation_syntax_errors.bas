' TEST: check-fail
' Spec language/string-interpolation, "Braces and quotes in an interpolated string": empty braces, a `{` that
' is not closed, a `}` alone, an error inside the braces at its own column, a format and a width (not
' available yet), and a string the line end cuts are each an error at their line.
$EXTENSIONS:INTERPOLATION
PRINT $"a{}b"
PRINT $"a{n b"
PRINT $"a}b"
PRINT $"total: {1 + }"
PRINT $"{price:0.00}"
PRINT $"{name$,10}"
PRINT $"abc
PRINT $"{a b}"
