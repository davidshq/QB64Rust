' A DIM that runs again in the edition next: spec language/arrays-and-types, the requirement of that name.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
TYPE Point
    x AS LONG
    label AS STRING
END TYPE
REF TYPE Box
    size AS LONG
END TYPE
ENUM Hue
    Red
    Green
END ENUM
DIM k AS LONG, turns AS LONG

PRINT "In a loop"
FOR k = 1 TO 2
    DIM n AS LONG, s AS STRING, l AS LIST OF LONG
    n = n + 1
    s = s + "x"
    l.Add(1)
    PRINT n; s; l.Count
NEXT

PRINT "Other types"
FOR k = 1 TO 2
    DIM p AS Point, m AS MAP OF STRING TO LONG, h AS Hue, b AS Box OR NOTHING, f AS STRING * 5, d AS DOUBLE, u AS _UNSIGNED _BYTE
    PRINT p.x; "["; p.label; "]"; m.Count; ENUMNAME$(h); ASC(f); d; u;
    IF b = NOTHING THEN PRINT "nothing" ELSE PRINT "a box"
    p.x = 7: p.label = "seven"
    m["a"] = 1
    h = Hue.Green
    b = NEW Box
    f = "abcde"
    d = 1.5
    u = 200
NEXT

PRINT "Arrays"
FOR k = 1 TO 2
    DIM a(3) AS LONG, c(k + 1) AS LONG, t(2) AS STRING, q(1) AS Point, r() AS STRING
    a(1) = a(1) + 1
    c(1) = c(1) + 1
    t(2) = t(2) + "t"
    q(1).label = q(1).label + "q"
    PRINT a(1); c(1); UBOUND(c); t(2); q(1).label
    TRY
        PRINT UBOUND(r)
    CATCH
        PRINT "no elements:"; ERR
    END TRY
    REDIM r(k)
    r(k) = "r"
NEXT

PRINT "In a SUB"
InSub
InSub

PRINT "A value on the line"
FOR k = 1 TO 2
    DIM v AS LONG = 5
    v = v + 1
    PRINT v;
NEXT
PRINT

PRINT "A jump back"
back:
DIM j AS LONG
j = j + 1
turns = turns + 1
PRINT j;
IF turns < 3 THEN GOTO back
PRINT

PRINT "STATIC"
Kept
Work
Work
Sized(3)
TRY
    Sized(5)
CATCH
    PRINT "error"; ERR
END TRY
SYSTEM

SUB InSub
    DIM k AS LONG
    FOR k = 1 TO 2
        DIM n AS LONG, s AS STRING, a(3) AS LONG, c(k + 1) AS LONG, t(2) AS STRING, q(k) AS Point, l AS LIST OF LONG
        n = n + 1
        s = s + "s"
        a(1) = a(1) + 1
        c(1) = c(1) + 1
        t(2) = t(2) + "t"
        q(1).label = q(1).label + "q"
        l.Add(1)
        PRINT n; s; a(1); c(1); UBOUND(c); t(2); q(1).label; UBOUND(q); l.Count
    NEXT
END SUB

SUB Kept
    DIM k AS LONG
    FOR k = 1 TO 2
        STATIC times AS LONG
        times = times + 1
        PRINT times;
    NEXT
    PRINT
END SUB

SUB Work STATIC
    DIM t AS LONG, i AS LONG
    FOR i = 1 TO 2
        DIM inner AS LONG
        inner = inner + 1
        t = t + 1
        PRINT t; inner
    NEXT
END SUB

SUB Sized (n AS LONG) STATIC
    DIM b(n) AS LONG
    PRINT UBOUND(b)
END SUB
