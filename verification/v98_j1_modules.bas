' Shared record types of two modules and of the main file, three of them named City.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
IMPORT World FROM "v98_mod/world.bas"
IMPORT Other AS O FROM "v98_mod/other.bas"
REF TYPE City
    a AS LONG
END TYPE
DIM s AS World.Side = NEW World.Side(title = "North")
DIM c AS World.City = NEW World.City(cname = "Cairo", owner = s)
DIM w AS World.City OR NOTHING
World.Show(c)
c = World.Capital("Rome")
World.Show(c)
IF World.best = c THEN PRINT "best"
IF World.best <> NOTHING THEN PRINT World.best.cname; World.best.owner.title
c.near.Add(NEW World.City(owner = s, cname = "near"))
FOR EACH w IN World.Roads(c)
    World.Show(w)
NEXT
DIM d AS World.Order
d.dest = c
IF d.dest <> NOTHING THEN PRINT d.dest.cname
Mine(c)
DIM b AS O.City = O.Make(5)
b.nxt = NEW O.City(pop = 7)
IF b.nxt <> NOTHING THEN PRINT b.pop; b.nxt.pop
DIM own AS City = NEW City(a = 9)
PRINT own.a
SYSTEM
SUB Mine (c AS World.City)
    IF c.army <> NOTHING THEN PRINT c.army.supply
END SUB
