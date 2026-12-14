$CONSOLE:ONLY
' Verification (2026-12-14): the twin of v95_a1_interp_values in plain QB64 (OpenSpec change
' string-interpolation): each interpolated string written as its text joined with +, each number in braces
' through _TOSTR$. QB64pe records it; v95_a1 must print the same.
DIM b AS _BYTE, ub AS _UNSIGNED _BYTE, i AS INTEGER, l AS LONG, q AS _INTEGER64, ul AS _UNSIGNED LONG
DIM s AS SINGLE, d AS DOUBLE, f AS _FLOAT, f2 AS _FLOAT, t AS STRING, fx AS STRING * 4, a(5) AS INTEGER
b = -5: ub = 250: i = -32768: l = 123456: q = -9007199254740993: ul = 4000000000
s = 0.5: d = 1D-08: f = 0.1##: f2 = 0.1#: t = "word": fx = "ab"
' Each numeric type, a string and a fixed-length string.
PRINT _TOSTR$(b) + "|" + _TOSTR$(ub) + "|" + _TOSTR$(i) + "|" + _TOSTR$(l) + "|" + _TOSTR$(q) + "|" + _TOSTR$(ul)
PRINT _TOSTR$(s) + "|" + _TOSTR$(d) + "|" + _TOSTR$(f) + "|" + _TOSTR$(f2)
PRINT "[" + t + "] [" + fx + "]"
' Calls, operators and string literals in braces.
PRINT _TOSTR$(s * 3) + " " + _TOSTR$(LEN(t)) + " " + UCASE$(t) + "!" + " " + "lit" + " " + _TOSTR$(-l \ 1000) + " " + _TOSTR$(d * 2 + 1)
' Doubled braces, a quote and a backslash in the text.
PRINT "{braces} and } alone {"
PRINT "say " + CHR$(34) + "hi" + CHR$(34) + " C:\temp\n"
' No braces, and an empty string.
PRINT "no braces"
PRINT "[" + "" + "]"; LEN("")
' As an argument, beside +, and in PRINT with ; (not with a comma: with its output redirected, QB64pe's
' comma writes spaces forever, DIVERGENCES-QB64PE.md D-011).
PRINT LEN(t + t); UCASE$("x" + _TOSTR$(l) + "y")
PRINT "<" + _TOSTR$(i) + ">"
PRINT "a"; _TOSTR$(1); _TOSTR$(2);
PRINT "b"
' The braces are evaluated left to right.
t = _TOSTR$(Mark%(1)) + " " + _TOSTR$(Mark%(2)) + " " + _TOSTR$(Mark%(3))
PRINT t
' A run-time error in braces: the handler sees the statement's line.
ON ERROR GOTO Handler
10 t = "before " + _TOSTR$(a(99)) + " after"
PRINT "[" + t + "]"
SYSTEM

Handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

FUNCTION Mark% (x AS INTEGER)
    PRINT "mark"; x
    Mark% = x
END FUNCTION
