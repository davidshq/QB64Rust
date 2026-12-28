' A resize while an element is passed BYREF: spec language/arrays-and-types, the requirement of that name.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
TYPE Point
    x AS LONG
    label AS STRING
    marks(2) AS LONG
END TYPE
DIM SHARED a() AS STRING, b() AS LONG, p() AS Point, l AS LIST OF LONG
DIM y() AS LONG, n AS LONG
REDIM a(3), b(3), p(3), y(3)
l.Add(1)

PRINT "A string"
Change(BYREF a(1))
PRINT a(1); UBOUND(a)
PRINT "After the call"
REDIM _PRESERVE a(10)
PRINT a(1); UBOUND(a)

PRINT "The element and the array"
Both(BYREF y(1), BYREF y())
PRINT y(1); UBOUND(y)

PRINT "Members"
Label(BYREF p(2).label)
Whole(BYREF p(2))
Marks(BYREF p(2).marks())
PRINT p(2).label; p(2).x; p(2).marks(1); UBOUND(p)

PRINT "ERASE and ToArray"
EraseIt(BYREF b(2))
FromList(BYREF b(2))
PRINT b(2); UBOUND(b)

PRINT "Through an array parameter"
Through(BYREF a())
PRINT a(1); UBOUND(a)
ThroughLong(BYREF b())
PRINT b(1); UBOUND(b)
REDIM _PRESERVE a(11)
PRINT a(1); UBOUND(a)

PRINT "Another array"
Other(BYREF a(1))
PRINT UBOUND(b)

PRINT "In a FUNCTION"
n = Nested(BYREF b(1), 3)
PRINT n; b(1)
REDIM b(4)
PRINT UBOUND(b)

PRINT "A resize in a later argument"
TRY
    Two(BYREF b(1), Resized)
CATCH
    PRINT "error"; ERR
END TRY
PRINT UBOUND(b)

PRINT "Left by an error"
TRY
    Fails(BYREF b(1))
CATCH
    PRINT "error"; ERR
END TRY
REDIM b(6)
PRINT UBOUND(b)

PRINT "Left by RETURN and EXIT SUB"
Leaves(BYREF b(1), 1)
Leaves(BYREF b(1), 2)
Leaves(BYREF b(1), 3)
REDIM b(7)
PRINT UBOUND(b)

PRINT "A copy"
Copy(b(1))
PRINT UBOUND(b)
SYSTEM

SUB Change (BYREF s AS STRING)
    TRY
        REDIM a(10)
    CATCH
        PRINT "error"; ERR
    END TRY
    s = "seven"
END SUB

SUB Both (BYREF x AS LONG, BYREF REDIM y() AS LONG)
    TRY
        REDIM y(9)
    CATCH
        PRINT "error"; ERR
    END TRY
    x = 4
END SUB

SUB ResizeP
    TRY
        REDIM p(20)
    CATCH
        PRINT "error"; ERR
    END TRY
END SUB

SUB Label (BYREF s AS STRING)
    ResizeP
    s = "label"
END SUB

SUB Whole (BYREF q AS Point)
    ResizeP
    q.x = 5
END SUB

SUB Marks (BYREF m() AS LONG)
    ResizeP
    m(1) = 6
END SUB

SUB EraseIt (BYREF x AS LONG)
    TRY
        ERASE b
    CATCH
        PRINT "error"; ERR
    END TRY
    x = 8
END SUB

SUB FromList (BYREF x AS LONG)
    TRY
        l.ToArray(b())
    CATCH
        PRINT "error"; ERR
    END TRY
    x = x + 1
END SUB

SUB Other (BYREF s AS STRING)
    REDIM b(12)
    s = "other"
END SUB

FUNCTION Nested (BYREF x AS LONG, depth AS LONG) RETURNS LONG
    x = x + 1
    IF depth > 1 THEN RETURN Nested(BYREF x, depth - 1) + 1
    TRY
        REDIM b(20)
    CATCH
        PRINT "error"; ERR
    END TRY
    RETURN 1
END FUNCTION

FUNCTION Resized RETURNS LONG
    REDIM b(30)
    RETURN 1
END FUNCTION

SUB Two (BYREF x AS LONG, n AS LONG)
    x = n
END SUB

SUB Fails (BYREF x AS LONG)
    x = 1
    ERROR 200
END SUB

SUB Leaves (BYREF x AS LONG, how AS LONG)
    IF how = 1 THEN EXIT SUB
    IF how = 2 THEN Leaves(BYREF b(2), 1)
    DO
        TRY
            IF how = 3 THEN EXIT SUB
        FINALLY
            x = how
        END TRY
        EXIT DO
    LOOP
END SUB

SUB Copy (x AS LONG)
    REDIM b(15)
    x = 1
END SUB

SUB Through (BYREF x() AS STRING)
    x(1) = "one"
    Again(BYREF x())
END SUB

SUB Again (BYREF x() AS STRING)
    Change(BYREF x(1))
END SUB

SUB ThroughLong (BYREF x() AS LONG)
    Grown(BYREF x(1))
END SUB

SUB Grown (BYREF x AS LONG)
    TRY
        REDIM b(200000)
    CATCH
        PRINT "error"; ERR
    END TRY
    x = 41
END SUB
