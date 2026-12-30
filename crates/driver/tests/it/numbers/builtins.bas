' The built-in functions and statements in the edition `next`: the types they give and what their arguments may be.
$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
DIM n AS LONG, k AS LONG, i AS INTEGER, flags AS LONG, q AS LONG, w AS _INTEGER64
DIM d AS DOUBLE, s AS SINGLE, f AS _FLOAT, v AS _UNSIGNED _INTEGER64, u AS _UNSIGNED LONG, t AS STRING
' A die: a whole number, stored without a word.
DIM good AS LONG
FOR k = 1 TO 1000
    n = INT(RND * 6) + 1
    IF n >= 1 AND n <= 6 THEN good = good + 1
NEXT
PRINT "die"; good
' Whole numbers from a fraction, each way of rounding.
d = -2.5: PRINT INT(d); FIX(d); _CEIL(d); _ROUND(d); CINT(d); CLNG(d)
d = 2.5000001: PRINT CINT(d); CLNG(d); _ROUND(d); CINT(2.5)
s = 7.75: f = 8.5: PRINT INT(s); FIX(f); _CEIL(s); _ROUND(f)
PRINT INT(5); FIX(-5); _CEIL(n * 0 + 3); CLNG(4)
' The mouse and the line of an error are whole numbers.
n = _MOUSEX: k = _MOUSEY: n = ERL: PRINT n; k
' ABS.
i = -32768: PRINT ABS(i)
v = 18446744073709551615: PRINT ABS(v)
PRINT ABS(-2.5); ABS(-7)
' Shifts.
n = -5: PRINT n * _SHL(1, 3)
flags = -1: flags = flags AND NOT _SHL(1, 3): PRINT flags
v = 1: PRINT _SHL(v, 63)
' The types of fractions.
n = 16777217: PRINT CSNG(n) = 16777216; CDBL(n)
PRINT SQR(2); VAL("0.1") + 1; VAL("2.7", LONG); CLNG(VAL("2.7"))
s = 2: PRINT SQR(s)
' A written fraction that is whole, as the value that its type has.
n = CSNG(16777217.0): PRINT n;: n = 16777217!: PRINT n;: n = CSNG(16777217): PRINT n;: n = CDBL(5): PRINT n
' By value.
n = -1: u = 5: PRINT _MIN(n, u); _MAX(n, u)
s = 1: q = 16777217: PRINT _MAX(s, q)
d = .4: PRINT _IIF(d, "true", "false")
' Digits.
k = -1: PRINT HEX$(-1); " "; HEX$(k); " "; HEX$(k + 0)
PRINT OCT$(-1); " "; OCT$(k + 0); " "; _BIN$(-2); " "; _BIN$(k * 2)
k = 255: PRINT HEX$(k + 1); " "; HEX$(INT(255.9)); " "; OCT$(k + 1); " "; _BIN$(k + 1)
i = -1: PRINT HEX$(i); " "; HEX$(-70000); " "; HEX$(-5000000000)
' What does not fit.
d = 1D+30
TRY
    PRINT INT(d)
CATCH
    PRINT "INT"; ERR
END TRY
TRY
    PRINT FIX(-d)
CATCH
    PRINT "FIX"; ERR
END TRY
TRY
    PRINT CLNG(3D+9)
CATCH
    PRINT "CLNG"; ERR
END TRY
TRY
    PRINT CINT(32767.5)
CATCH
    PRINT "CINT"; ERR
END TRY
PRINT CINT(32767.4); CLNG(-2147483648.5); CLNG(2147483647.4#)
TRY
    PRINT CSNG(1D+300 * d)
CATCH
    PRINT "CSNG"; ERR
END TRY
d = 9223372036854774784: PRINT INT(d)
d = 9223372036854775808#
TRY
    PRINT INT(d)
CATCH
    PRINT "2^63"; ERR
END TRY
d = -d: PRINT INT(d)
w = INT(d)
TRY
    PRINT ABS(w)
CATCH
    PRINT "ABS"; ERR
END TRY
w = 4294967298
TRY
    PRINT LEFT$("abcdef", w)
CATCH
    PRINT "LEFT$"; ERR
END TRY
w = 3000000000
TRY
    PRINT LEFT$("abcdef", w)
CATCH
    PRINT "LEFT$"; ERR
END TRY
' Stores that raise an error and change nothing.
t = "abc"
n = 70000
TRY
    ASC(t, 1) = n
CATCH
    PRINT "ASC"; ERR; t
END TRY
ASC(t, 2) = 65: PRINT t
i = 5: k = 6
TRY
    READ i, k
CATCH
    PRINT "READ"; ERR; i; k
END TRY
RESTORE good
READ i, k: PRINT i; k
DATA 70000,8
good:
DATA 7,8
SYSTEM
