' TEST: check-ok
' Fields through references, items, elements, a FUNCTION's result and lists in fields; passing, with PARAMS on; the
' group QB64RUST turns REFTYPES on (spec `compiler/extensions`, "The group turns shared records on").
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
REF TYPE Side
    sname AS STRING
    cash AS LONG
END TYPE
TYPE Spot
    x AS INTEGER
    note AS STRING
END TYPE
REF TYPE City
    cname AS STRING
    code AS STRING * 4
    at AS Spot
    owner AS Side
    near AS LIST OF City
    byname AS MAP OF STRING TO City
END TYPE
DIM s AS Side = NEW Side(sname = "North", cash = 5), c AS City = NEW City(owner = s, code = "ABCD")
DIM cities AS LIST OF City = [c, NEW City(cname = "Rome", owner = s)], n AS LONG, f AS STRING
c.owner.cash += 10
c.at.x = 3: c.at.note += "note"
cities[0].owner.cash = cities[1].owner.cash * 2
cities[n].near.Add(c)
cities[0].near[0].cname = "near"
c.byname["x"] = cities[1]
c.byname["x"].owner = s
PRINT Capital(s).owner.sname; Capital(s).near.Count
Capital(s).cname = "Capital"
SWAP c.owner.cash, s.cash
DIM d AS City = cities[0]: SWAP c, d
f = LEFT$(c.cname, 2) + c.code
MID$(c.cname, 1, 1) = "x"
INPUT c.cname, s.cash
PRINT LEN(c.cname); LEN(c.code); c = cities[0]
Hold(c): Hold(cities[1]): Hold(Capital(s)): Replace(BYREF c)
FOR n = 1 TO c.owner.cash: NEXT
SELECT CASE c.owner.cash
    CASE 1 TO 5: PRINT "few"
END SELECT

SUB Hold (c AS City)
    c.cname = "Held"
END SUB
SUB Replace (BYREF c AS City)
    c = NEW City(owner = c.owner)
END SUB
FUNCTION Capital (s AS Side) RETURNS City
    RETURN NEW City(owner = s)
END FUNCTION
