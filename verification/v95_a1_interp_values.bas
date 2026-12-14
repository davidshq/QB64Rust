$EXTENSIONS:INTERPOLATION
$CONSOLE:ONLY
' Verification (2026-12-14): interpolated strings, $"...{expr}..." (OpenSpec change string-interpolation; spec
' language/string-interpolation). Each numeric type in braces is written as _TOSTR$ writes it, a string as it
' is; "" is a quote, {{ and }} a brace, and a backslash is plain text. QB64pe rejects every $EXTENSIONS line;
' this program is judged by its output in tests\verification\diverged\. Its twin v95_a2_interp_values_twin
' writes each interpolated string as text joined with + and _TOSTR$, and QB64pe records it: the output must be
' the same.
DIM b AS _BYTE, ub AS _UNSIGNED _BYTE, i AS INTEGER, l AS LONG, q AS _INTEGER64, ul AS _UNSIGNED LONG
DIM s AS SINGLE, d AS DOUBLE, f AS _FLOAT, f2 AS _FLOAT, t AS STRING, fx AS STRING * 4, a(5) AS INTEGER
b = -5: ub = 250: i = -32768: l = 123456: q = -9007199254740993: ul = 4000000000
s = 0.5: d = 1D-08: f = 0.1##: f2 = 0.1#: t = "word": fx = "ab"
' Each numeric type, a string and a fixed-length string.
PRINT $"{b}|{ub}|{i}|{l}|{q}|{ul}"
PRINT $"{s}|{d}|{f}|{f2}"
PRINT $"[{t}] [{fx}]"
' Calls, operators and string literals in braces.
PRINT $"{s * 3} {LEN(t)} {UCASE$(t) + "!"} {"lit"} {-l \ 1000} {d * 2 + 1}"
' Doubled braces, a quote and a backslash in the text.
PRINT $"{{braces}} and }} alone {{"
PRINT $"say ""hi"" C:\temp\n"
' No braces, and an empty string.
PRINT $"no braces"
PRINT "[" + $"" + "]"; LEN($"")
' As an argument, beside +, and in PRINT with ; (not with a comma: with its output redirected, QB64pe's
' comma writes spaces forever, DIVERGENCES-QB64PE.md D-011).
PRINT LEN($"{t}{t}"); UCASE$($"x{l}y")
PRINT "<" + $"{i}" + ">"
PRINT $"a"; $"{1}"; $"{2}";
PRINT $"b"
' The braces are evaluated left to right.
t = $"{Mark%(1)} {Mark%(2)} {Mark%(3)}"
PRINT t
' A run-time error in braces: the handler sees the statement's line.
ON ERROR GOTO Handler
10 t = $"before {a(99)} after"
PRINT "[" + t + "]"
SYSTEM

Handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

FUNCTION Mark% (x AS INTEGER)
    PRINT "mark"; x
    Mark% = x
END FUNCTION
