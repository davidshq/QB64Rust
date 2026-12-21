$CONSOLE:ONLY
' Verification (2026-12-21): the twin of v93_c1_static_values in plain QB64 (Q16 of the language
' specification): each STATIC with a value written as a STATIC and an assignment at the first call, which a flag
' that CLEAR also resets tells. QB64pe records it; v93_c1 must print the same.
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
    STATIC n AS LONG, small AS INTEGER, half AS SINGLE, third AS DOUBLE
    STATIC big AS _INTEGER64, u AS _UNSIGNED LONG, b AS _BYTE, started AS LONG
    IF started = 0 THEN
        started = -1
        n = Start + 1: small = 2.5: half = 1 / 2: third = 1 / 3
        big = 2 ^ 40: u = 4000000000: b = -128
    END IF
    n = n + 1
    PRINT n; small; half; third; big; u; b
    small = small + 1
END SUB

' One variable for every call, recursive calls too.
SUB Again (k AS LONG)
    STATIC depth AS LONG, started AS LONG
    IF started = 0 THEN started = -1: depth = 5
    depth = depth + 1
    PRINT "depth"; depth
    IF k > 1 THEN Again k - 1
END SUB

' A string joined from constants, and a STRING * 4 filled with spaces.
SUB Words
    STATIC s AS STRING, f AS STRING * 4, started AS LONG
    IF started = 0 THEN started = -1: s = "a" + CHR$(66): f = "xy"
    PRINT "["; s; "]["; f; "]"
    s = s + "c"
    f = "1234"
END SUB
