$EXTENSIONS:INTERPOLATION
$CONSOLE:ONLY
' Verification (2026-12-16): a string in braces is copied where it stands (spec language/string-interpolation,
' "An interpolated string is a value"; review of pull request 44). A later pair of braces that changes the
' variable does not change the text already taken, for a variable, an element, a member and a built-in that
' gives its argument back (LTRIM$ of a string with no leading space). An interpolated string passed to a SUB
' by reference is a value: the SUB does not change the variable. QB64pe rejects every $EXTENSIONS line; this
' program is judged by its output in tests\verification\diverged\.
TYPE Holder
    s AS STRING
END TYPE
DIM SHARED s AS STRING, a(2) AS STRING, h AS Holder
s = "A"
PRINT $"{s}{Bang$}"
s = "A"
PRINT $"{s}-{s}{Bang$}{s}"
s = "A"
PRINT $"[{LTRIM$(s)}]{Bang$}"
a(1) = "x"
PRINT $"{a(1)}{SetAll$}{a(1)}"
h.s = "m"
PRINT $"{h.s}{SetAll$}{h.s}"
' Passed by reference to a SUB of the old kind: the SUB changes its own copy.
t$ = "keep"
Change $"{t$}"
PRINT t$
Change $"{t$}{t$}"
PRINT t$
' A plain join with + keeps QB64pe's order of reads: the variable is read after the call changes it.
s = "A"
PRINT s + Bang$
SYSTEM

FUNCTION Bang$
    s = "B"
    Bang$ = "!"
END FUNCTION

FUNCTION SetAll$
    a(1) = "y"
    h.s = "n"
    SetAll$ = "|"
END FUNCTION

SUB Change (x AS STRING)
    x = "changed"
END SUB
