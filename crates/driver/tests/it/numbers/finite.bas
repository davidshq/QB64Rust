' `/` by 0 and results that are infinite or no number, in the edition `next`: the error is raised where the value is used.
$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
DIM s AS SINGLE, d AS DOUBLE, f AS _FLOAT, n AS LONG, total AS LONG
DIM s0 AS SINGLE, d0 AS DOUBLE, f0 AS _FLOAT, t AS STRING, l AS LIST OF DOUBLE
' By 0.
TRY
    PRINT total / n
CATCH
    PRINT "PRINT"; ERR
END TRY
s = 1: d = 1: f = 1: t = "old"
TRY
    s = s / s0
CATCH
    PRINT "SINGLE"; ERR; s
END TRY
TRY
    d = d / d0
CATCH
    PRINT "DOUBLE"; ERR; d
END TRY
TRY
    f = f / f0
CATCH
    PRINT "_FLOAT"; ERR; f
END TRY
TRY
    IF s / s0 > 1 THEN PRINT "no" ELSE PRINT "no"
CATCH
    PRINT "IF"; ERR
END TRY
TRY
    IF d / d0 THEN PRINT "no" ELSE PRINT "no"
CATCH
    PRINT "IF"; ERR
END TRY
TRY
    Take(f / f0)
CATCH
    PRINT "argument"; ERR
END TRY
TRY
    t = $"{total / n}"
CATCH
    PRINT "text "; t; ERR
END TRY
TRY
    n = CLNG(5 / n)
CATCH
    PRINT "CLNG"; ERR; n
END TRY
n = 4: PRINT 1 / n; n / 3; 6 / 4
' Too large.
s = 3E+38: d = 1D+308: f = 1D+308
FOR n = 1 TO 6
    TRY
        IF n = 1 THEN s = s * 10
        IF n = 2 THEN d = d * 10
        IF n = 3 THEN PRINT s * 10
        IF n = 4 THEN PRINT d * 10
        IF n = 5 THEN IF d * 10 > 1 THEN PRINT "no" ELSE PRINT "no"
        IF n = 6 THEN t = $"{d * 10}"
        PRINT "no"
    CATCH
        PRINT "large"; n; ERR
    END TRY
NEXT
PRINT s; d; t
TRY
    Take(d * d)
CATCH
    PRINT "argument"; ERR
END TRY
TRY
    t = STR$(d * d)
CATCH
    PRINT "STR$"; ERR; " "; t
END TRY
TRY
    l = [1, d * d]
CATCH
    PRINT "item"; ERR; l.Count
END TRY
TRY
    PRINT Twice(d)
CATCH
    PRINT "result"; ERR
END TRY
TRY
    IF d * d THEN PRINT "no" ELSE PRINT "no"
CATCH
    PRINT "condition"; ERR
END TRY
TRY
    SELECT CASE d * d
        CASE 1: PRINT "no"
        CASE ELSE: PRINT "no"
    END SELECT
CATCH
    PRINT "SELECT"; ERR
END TRY
' A _FLOAT holds more.
FOR n = 1 TO 5: f = f * f: IF n = 3 THEN EXIT FOR
NEXT
PRINT f > d
TRY
    FOR n = 1 TO 5: f = f * f: NEXT
CATCH
    PRINT "_FLOAT"; ERR; f > d
END TRY
' No number.
d = 0
TRY
    PRINT 1D+308 * 10 * d
CATCH
    PRINT "no number"; ERR
END TRY
' Into a narrower type.
d = 1D+300: s = 5
TRY
    s = d
CATCH
    PRINT "SINGLE"; ERR; s
END TRY
TRY
    d = f
CATCH
    PRINT "DOUBLE"; ERR; d = 1D+300
END TRY
' Large on the way only.
d = 1D+308: PRINT 1 / (d * 10)
SYSTEM
SUB Take (x AS DOUBLE)
    PRINT "no"; x
END SUB
FUNCTION Twice## (x AS DOUBLE)
    Twice = x * 2 * x * x * x * x * x * x * x * x * x * x * x * x * x * x * x * x * x * x * x * x * x
END FUNCTION
