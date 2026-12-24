$EXTENSIONS:DIMINIT
$CONSOLE:ONLY
' Verification (2026-12-21): STATIC with a first value (Q16 of the language specification; spec
' language/arrays-and-types, "A STATIC item with a value"). The value is a constant, stored once when the
' program starts and again by CLEAR. QB64pe rejects it, at the first value; this program is judged by its output
' in tests\verification\diverged\. Its twin v93_c2_static_values_twin sets each value at the first call, and
' QB64pe records it: the output must be the same.
CONST Start = 100
Tally
Tally
Again 3
Words
Words
CLEAR
Tally
Words
SYSTEM

' Each numeric type, a value rounded to an INTEGER, fractions, a power and a CONST in the value.
SUB Tally
    STATIC n AS LONG = Start + 1, small AS INTEGER = 2.5, half AS SINGLE = 1 / 2, third AS DOUBLE = 1 / 3
    STATIC big AS _INTEGER64 = 2 ^ 40, u AS _UNSIGNED LONG = 4000000000, b AS _BYTE = -128
    n = n + 1
    PRINT n; small; half; third; big; u; b
    small = small + 1
END SUB

' One variable for every call, recursive calls too.
SUB Again (k AS LONG)
    STATIC depth AS LONG = 5
    depth = depth + 1
    PRINT "depth"; depth
    IF k > 1 THEN Again k - 1
END SUB

' A string joined from constants, and a STRING * 4 filled with spaces.
SUB Words
    STATIC s AS STRING = "a" + CHR$(66), f AS STRING * 4 = "xy"
    PRINT "["; s; "]["; f; "]"
    s = s + "c"
    f = "1234"
END SUB
