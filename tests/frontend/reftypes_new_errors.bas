' TEST: check-fail
' What NEW takes (spec `language/shared-records`, "Making a record with NEW" and "A field that must refer to a
' record"), and what its value may be stored into.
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
TYPE Spot
    x AS LONG
END TYPE
DIM a AS Army = NEW Army, c AS City = NEW City(owner = a), n AS LONG, s AS STRING, p AS Spot
a = NEW Army(gold = 5)
a = NEW Army(supply = 1, title = "x", supply = 2)
a = NEW Army(5)
a = NEW Army(title = 5)
a = NEW Army(supply = "five")
c = NEW City(cname = "Richmond")
c = NEW City
c = NEW City(owner = c)
c = NEW City(owner = NOTHING)
c = NEW City(owner = a, army = 5)
c = NEW City(owner = a, roads = a)
c = NEW Spot
c = NEW Nowhere(x = 1)
c = NEW LONG
a = c
a = NEW City(owner = a)
a = 5
a = "x"
a = p
n = a
s = a
c = NOTHING
p = a
p.x = a
n = a + 1
n = -a
IF a THEN PRINT n
a.gold = 1
a.title.x = 1
c.owner.gold = 1
NEW Army
n = NOTHING
