' TEST: check-fail
' What `=` and `<>` take of references (spec `language/shared-records`, "Comparing references").
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
REF TYPE Army
    title AS STRING
    supply AS LONG
END TYPE
REF TYPE City
    cname AS STRING
    owner AS Army
    army AS Army OR NOTHING
    roads AS LIST OF LONG
END TYPE
DIM a AS Army = NEW Army, b AS Army = a, c AS City = NEW City(owner = a), n AS LONG
PRINT a = b; a <> c.army; NOTHING = c.army; a = NOTHING
PRINT a < b
PRINT a > b
PRINT a <= b
PRINT a >= NOTHING
PRINT a = c
PRINT a = 5
PRINT "x" <> a
PRINT NOTHING = NOTHING
PRINT n = NOTHING
PRINT c.roads = NOTHING
PRINT a AND b
PRINT a = b = n
SELECT CASE a
    CASE b: PRINT "b"
END SELECT
