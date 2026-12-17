' TEST: check-fail
' Spec language/string-interpolation, "An interpolated string is a value": `$"{s$}"` is a string of its own,
' never the variable `s$`, so it is no BYREF argument (spec language/procedures, "What a BYREF argument may be").
$EXTENSIONS:PARAMS,INTERPOLATION
s$ = "A"
Mark BYREF $"{s$}"
Mark BYREF $"{s$}{s$}"

SUB Mark (BYREF x AS STRING)
    x = "Z"
END SUB
