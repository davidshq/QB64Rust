' The features that the edition `next` turns on where they meet its rules on numbers, copies and declarations. There is no
' `$EXTENSIONS` line: the edition alone turns them on. A 6 is the error of a number that does not fit, and the number after
' it is what the target still holds.
$CONSOLE:ONLY
ENUM Hue
    Red
    Green
END ENUM
TYPE Tally
    n AS INTEGER
    hits(2) AS _UNSIGNED _BYTE
END TYPE
REF TYPE Town
    men AS INTEGER
END TYPE
DIM i AS INTEGER = 32767, b AS _UNSIGNED _BYTE = 250, d AS DOUBLE = .5, r AS LONG = 1, small AS _BYTE = 5
DIM t AS Tally, l AS LIST OF INTEGER, m AS MAP OF STRING TO _BYTE, a(2) AS LONG

PRINT "+=, -= and *="
TRY
    i += 1
CATCH
    PRINT ERR; i
END TRY
TRY
    b -= 251
CATCH
    PRINT ERR; b
END TRY
i = 200
TRY
    i *= 200
CATCH
    PRINT ERR; i
END TRY
i *= 100: d += 1: b += 5
PRINT i; d; b

PRINT "Members and items"
t.n = -32768: t.hits(1) = 255: l.Add(32767): m["a"] = 127
TRY
    t.n -= 1
CATCH
    PRINT ERR; t.n
END TRY
TRY
    t.hits(1) += 1
CATCH
    PRINT ERR; t.hits(1)
END TRY
TRY
    l[0] += 1
CATCH
    PRINT ERR; l[0]
END TRY
TRY
    m["a"] += 1
CATCH
    PRINT ERR; m["a"]
END TRY

PRINT "Results"
PRINT Narrow(100)
TRY
    PRINT Narrow(200)
CATCH
    PRINT ERR
END TRY
a(1), r = Two(5)
PRINT a(1); r
TRY
    a(1), r = Two(127)
CATCH
    PRINT ERR; a(1); r
END TRY
TRY
    small, r = Wide(300)
CATCH
    PRINT ERR; small; r
END TRY

PRINT "Arguments"
i = 32766
Bump(BYREF i, 1)
PRINT i
TRY
    Bump(BYREF i, 1)
CATCH
    PRINT ERR; i
END TRY
r = 300
TRY
    Keep(r)
CATCH
    PRINT ERR
END TRY
t.n = 4
Change(t)
PRINT t.n
DIM c AS Town = NEW Town(men = 32766)
Grow(c)
PRINT c.men
TRY
    Grow(c)
CATCH
    PRINT ERR; c.men
END TRY

PRINT "Declarations"
FOR r = 1 TO 2
    DIM fresh AS LONG
    fresh += r
    PRINT fresh;
NEXT
PRINT
r = 40000
TRY
    DIM w AS INTEGER = r
    PRINT "no"; w
CATCH
    PRINT ERR
END TRY
Count()
TRY
    Count()
CATCH
    PRINT ERR
END TRY
FOR u AS _UNSIGNED _BYTE = 254 TO 255: PRINT u;: NEXT
PRINT
l.Add(-7)
FOR EACH v AS LONG IN l: PRINT v + 1;: NEXT
PRINT

PRINT "Text"
DIM h AS Hue = Hue.Green
PRINT $"{h} {7 / 2} {r * 100000} {LEN("é")}"
SYSTEM

FUNCTION Narrow (n AS LONG) RETURNS _BYTE
    RETURN n
END FUNCTION

FUNCTION Two (n AS LONG) RETURNS (x AS INTEGER, y AS _BYTE)
    RETURN n, n + 1
END FUNCTION

FUNCTION Wide (n AS LONG) RETURNS (x AS LONG, y AS LONG)
    RETURN n, n + 1
END FUNCTION

SUB Bump (BYREF x AS INTEGER, more AS LONG)
    x += more
END SUB

SUB Keep (x AS _BYTE)
    PRINT "no"; x
END SUB

SUB Change (x AS Tally)
    x.n = 9
END SUB

SUB Grow (x AS Town)
    x.men += 1
END SUB

SUB Count
    STATIC n AS _BYTE = 126
    n += 1
    PRINT n
END SUB
