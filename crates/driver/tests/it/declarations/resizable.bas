' Fixed and resizable arrays in the edition next: spec language/arrays-and-types, and BYREF REDIM of language/procedures.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
TYPE Point
    x AS LONG
    label AS STRING
END TYPE
DIM k AS LONG, n AS LONG

PRINT "A resizable array"
DIM b() AS LONG
TRY
    PRINT b(0)
CATCH
    PRINT "no elements yet:"; ERR
END TRY
REDIM b(3)
b(2) = 5
REDIM _PRESERVE b(9)
PRINT UBOUND(b); b(2)
REDIM _RETAIN b(-1 TO 12)
PRINT LBOUND(b); UBOUND(b); b(2)
REDIM b(4) AS LONG
PRINT UBOUND(b); b(2)

PRINT "ERASE"
ERASE b
TRY
    PRINT UBOUND(b)
CATCH
    PRINT "erased:"; ERR
END TRY

PRINT "An upper bound below the lower"
n = 2
TRY
    DIM low(5 TO n) AS LONG
    PRINT "no"
CATCH
    PRINT "DIM:"; ERR
END TRY
REDIM b(4)
TRY
    REDIM b(n + 1 TO n)
    PRINT "no"
CATCH
    PRINT "REDIM:"; ERR
END TRY
TRY
    PRINT UBOUND(b)
CATCH
    PRINT "no elements left:"; ERR
END TRY

PRINT "ERASE of fixed arrays"
n = 5
DIM f(n) AS LONG, words(n) AS STRING, fixed(3) AS LONG
f(1) = 4: words(5) = "five": fixed(3) = 3
ERASE f, words, fixed
PRINT UBOUND(f); f(1); UBOUND(words); "["; words(5); "]"; UBOUND(fixed); fixed(3)

PRINT "Shared"
DIM SHARED s() AS LONG
Fill(4)
PRINT UBOUND(s); s(4)
Hide
PRINT UBOUND(s); s(4)

PRINT "In procedures"
Grid
PRINT Depth(3)
Counted
Counted
FOR k = 1 TO 2
    Copied(s())
NEXT
PRINT UBOUND(s); s(4)

PRINT "In a block"
FOR k = 1 TO 2
    DIM inner() AS Point
    REDIM inner(k)
    inner(k).label = inner(k).label + "p"
    PRINT UBOUND(inner); inner(k).label
NEXT

PRINT "BYREF REDIM"
DIM names() AS STRING, few(2) AS STRING
Grow(BYREF names(), 2)
names(2) = "two"
Grow(BYREF names(), 6)
PRINT UBOUND(names); names(2); names(6)
few(1) = "one"
Wipe(BYREF few())
PRINT UBOUND(few); "["; few(1); "]"
Wipe(BYREF names())
PRINT UBOUND(names); "["; names(2); "]"
Release(BYREF names())
TRY
    PRINT UBOUND(names)
CATCH
    PRINT "released:"; ERR
END TRY

PRINT "ToArray"
DIM l AS LIST OF LONG, got() AS LONG
l.Add(7): l.Add(8)
l.ToArray(got())
PRINT UBOUND(got); got(1)

PRINT "Never resized"
Unsized
Unsized
PRINT Again(2)

SYSTEM

SUB Fill (n AS LONG)
    REDIM s(n)
    s(n) = n * 2
END SUB

SUB Hide
    DIM s(9) AS LONG
    s(4) = 99
END SUB

SUB Grid
    DIM g() AS LONG
    REDIM g(2, 3)
    g(2, 3) = 7
    PRINT UBOUND(g, 2); g(2, 3)
END SUB

FUNCTION Depth (n AS LONG) RETURNS LONG
    DIM own() AS LONG, below AS LONG
    REDIM own(n)
    own(n) = n
    IF n > 1 THEN below = Depth(n - 1)
    RETURN own(n) + UBOUND(own) + below
END FUNCTION

SUB Counted
    STATIC kept() AS LONG, calls AS LONG
    calls = calls + 1
    REDIM _PRESERVE kept(calls)
    kept(calls) = calls
    PRINT UBOUND(kept); kept(1)
END SUB

SUB Copied (a() AS LONG)
    a(4) = a(4) + 1
    ERASE a
    PRINT UBOUND(a); a(4)
END SUB

SUB Grow (BYREF REDIM a() AS STRING, n AS LONG)
    REDIM _PRESERVE a(n)
    a(n) = "n"
END SUB

SUB Wipe (BYREF a() AS STRING)
    ERASE a
END SUB

SUB Release (BYREF REDIM a() AS STRING)
    ERASE a
END SUB

SUB Unsized
    DIM unused() AS LONG, given() AS LONG, i AS LONG
    ERASE unused
    TakesAny(given())
    FOR i = 1 TO 2
        DIM r() AS STRING
        TRY
            PRINT UBOUND(r)
        CATCH
            PRINT ERR;
        END TRY
        REDIM r(i)
        r(i) = r(i) + "z"
        PRINT r(i);
    NEXT
    PRINT
END SUB

SUB TakesAny (a() AS LONG)
END SUB

FUNCTION Again (n AS LONG) RETURNS LONG
    back:
    DIM a() AS LONG, t AS STRING, b(n) AS STRING
    REDIM _PRESERVE a(n)
    b(n) = b(n) + "b"
    t = t + "t"
    a(n) = a(n) + LEN(t) + LEN(b(n))
    IF n > 0 THEN
        n = n - 1
        GOTO back
    END IF
    RETURN a(0)
END FUNCTION
