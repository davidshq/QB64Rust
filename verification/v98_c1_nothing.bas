' NOTHING at run time, error 91 handled, failed reads, and when a record is released.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
' errors and order
DECLARE LIBRARY "v98_lib/refs"
    FUNCTION live_refs& ()
    SUB collect ()
END DECLARE
REF TYPE Side
    title AS STRING
    cash AS LONG
    rate AS DOUBLE
END TYPE
REF TYPE City
    cname AS STRING
    owner AS Side
    army AS Army OR NOTHING
END TYPE
REF TYPE Army
    title AS STRING
    supply AS LONG
    code AS STRING * 3
    log AS LIST OF STRING
END TYPE

DIM SHARED calls AS LONG
DIM SHARED gs AS Side OR NOTHING
ON ERROR GOTO h
DIM s AS Side = NEW Side(title = "S", cash = 5)
DIM c AS City = NEW City(cname = "C", owner = s, army = NEW Army(title = "first", supply = 9, code = "xyz"))
IF c.army <> NOTHING THEN Disband(c): PRINT c.army.title; "next"
PRINT "after"
IF c.army = NOTHING THEN PRINT "none"
' a store through NOTHING does nothing
IF c.army <> NOTHING OR 1 THEN PRINT "x"
DIM x AS City OR NOTHING
DIM cities AS LIST OF City
cities.Add(c)
cities.Add(NEW City(cname = "D", owner = s))
x = cities[99]
PRINT "x"; x = NOTHING
' a function that gives nothing
PRINT Nobody(1).title; "|"
PRINT "still"
' the record is kept while the value is found
c.army = NEW Army(title = "second")
IF c.army <> NOTHING THEN c.army.supply = Lose(c)
PRINT live_refs&; c.army = NOTHING
c.army = NEW Army(title = "third", supply = 4)
IF c.army <> NOTHING THEN PRINT c.army.supply + Lose(c); c.cname
PRINT live_refs&; c.army = NOTHING
c.army = NEW Army(title = "fourth", supply = 4)
IF c.army <> NOTHING THEN Show(c.army, c)
PRINT live_refs&
' compound, swap, strings
s.cash += 10: s.title += "ide": s.rate = 1.5
s.cash = s.cash * 2
PRINT s.cash; s.title; s.rate
DIM t AS Side = NEW Side(title = "T", cash = 1)
DIM u AS Side = s
SWAP s.cash, t.cash
PRINT s.cash; t.cash; u.cash
SWAP s, t
PRINT s.title; t.title; u = t; u = s
' reads into fields
DATA 12,hello
READ s.cash, s.title
PRINT s.cash; s.title
MID$(s.title, 1, 1) = "J": PRINT s.title
LSET s.title = "ab": PRINT s.title; "|"
' functions through results
PRINT Pick(s, t, 1).title; Pick(s, t, 2).title; calls
Pick(s, t, 1).cash = 77
PRINT s.cash
Bump(s.cash)
PRINT s.cash
BumpRef(BYREF s.cash)
PRINT s.cash
gs = s
Other(BYREF s)
PRINT s.title; live_refs&
Rec(5)
PRINT live_refs&
SYSTEM
h:
PRINT "error"; ERR
RESUME NEXT

SUB Disband (c AS City)
    c.army = NOTHING
END SUB
FUNCTION Nobody (n AS LONG) RETURNS Side
END FUNCTION
FUNCTION Lose (c AS City) RETURNS LONG
    c.army = NOTHING
    RETURN 3
END FUNCTION
SUB Show (a AS Army, c AS City)
    c.army = NOTHING
    PRINT a.title; a.supply; live_refs&
END SUB
FUNCTION Pick (a AS Side, b AS Side, n AS LONG) RETURNS Side
    calls = calls + 1
    IF n = 1 THEN RETURN a
    RETURN b
END FUNCTION
SUB Bump (n AS LONG)
    n = n + 1
END SUB
SUB BumpRef (BYREF n AS LONG)
    n = n + 1
END SUB
SUB Other (BYREF s AS Side)
    s = NEW Side(title = "other")
END SUB
SUB Rec (n AS LONG)
    DIM a AS Army = NEW Army(supply = n)
    a.log.Add("x")
    IF n > 0 THEN Rec(n - 1) ELSE PRINT "deep"; live_refs&
END SUB
