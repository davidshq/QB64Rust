' TEST: check-fail
' A value that may be NOTHING and has no name to test: an element, a FUNCTION's result; and a FUNCTION's RETURN of
' one that has no test (spec `language/shared-records`, "A dot on a value that may be NOTHING needs a test").
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
REF TYPE City
    cname AS STRING
    near AS City OR NOTHING
END TYPE
DIM cities(3) AS City OR NOTHING, c AS City = NEW City, n AS LONG
IF cities(1) <> NOTHING THEN PRINT cities(1).cname
PRINT Find(1).cname
c = Find(1)
Replace(BYREF c)
IF c.near <> NOTHING THEN
    Change(c)
    PRINT c.near.cname
    Replace(BYREF c)
    PRINT c.near.cname
END IF

FUNCTION Find (n AS LONG) RETURNS City OR NOTHING
    RETURN NOTHING
END FUNCTION
FUNCTION Must (n AS LONG) RETURNS City
    DIM w AS City OR NOTHING = Find(n)
    IF n > 2 _ANDALSO w <> NOTHING THEN RETURN w
    RETURN w
END FUNCTION
SUB Change (c AS City)
    c = NEW City
END SUB
SUB Replace (BYREF c AS City)
    c = NEW City
END SUB
