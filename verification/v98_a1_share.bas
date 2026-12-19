' Shared records: NEW, fields of each kind, two names of one record, passing (OpenSpec change ref-type).
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST

DECLARE LIBRARY "v98_lib/refs"
    FUNCTION live_refs& ()
    SUB collect ()
END DECLARE

REF TYPE Side
    title AS STRING
    cash AS LONG
END TYPE

TYPE Spot
    x AS INTEGER
    note AS STRING
END TYPE

REF TYPE City
    cname AS STRING
    men AS LONG
    code AS STRING * 4
    at AS Spot
    owner AS Side
    army AS Army OR NOTHING
    roads AS LIST OF LONG
    near AS LIST OF City
END TYPE

REF TYPE Army
    supply AS LONG
    home AS City OR NOTHING
END TYPE

DIM north AS Side = NEW Side(title = "North", cash = 100)
DIM spot AS Spot
spot.x = 7: spot.note = "seven"
DIM c AS City = NEW City(cname = "Cairo", men = 5 + 2, code = "CAIRO", at = spot, owner = north)
PRINT c.cname; c.men; "["; c.code; "]"; c.at.x; c.at.note; " "; c.owner.title; c.owner.cash
PRINT live_refs&

DIM d AS City = c
d.men = d.men + 10
d.at.x = 9
d.at.note = "nine"
d.code = "AB"
PRINT c.men; c.at.x; c.at.note; "["; c.code; "]"
IF c = d THEN PRINT "same"
IF c.army = NOTHING THEN PRINT "no army"

c.roads.Add(3)
c.roads.Add(4)
c.roads[1] = 40
PRINT c.roads.Count; c.roads[0]; c.roads[1]

c.army = NEW Army(supply = 12, home = c)
Feed(c, 5)
IF c.army <> NOTHING _ANDALSO c.army.home <> NOTHING THEN PRINT c.army.supply; c.army.home.cname
PRINT live_refs&
Change(c)
PRINT c.cname
PRINT Made("Paris", north).cname; live_refs&

DIM cities AS LIST OF City
cities.Add(c)
cities.Add(Made("Rome", c.owner))
cities.Add(NEW City(cname = "Oslo", owner = north))
DIM t AS City OR NOTHING
FOR EACH t IN cities
    t.men = t.men + 1
    PRINT t.cname; t.men;
NEXT
PRINT
PRINT live_refs&
north.cash = north.cash - 30
PRINT cities[2].owner.cash
SYSTEM

SUB Feed (c AS City, n AS LONG)
    IF c.army <> NOTHING THEN c.army.supply = c.army.supply + n
END SUB

SUB Change (c AS City)
    c.cname = "Cairo II"
    c = NEW City(cname = "lost", owner = c.owner)
END SUB

FUNCTION Made (n AS STRING, s AS Side) RETURNS City
    RETURN NEW City(cname = n, owner = s)
END FUNCTION
