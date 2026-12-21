' A game of sides, cities and armies, played for several turns and cleared, twice (docs\studies\65 section 3.1).
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
DECLARE LIBRARY "v98_lib/refs"
    FUNCTION live_refs& ()
    SUB collect ()
END DECLARE

TYPE Position
    x AS LONG
    y AS LONG
END TYPE
REF TYPE Side
    sname AS STRING
    cash AS LONG
    is_computer AS INTEGER
END TYPE
REF TYPE City
    cname AS STRING
    place AS Position
    owner AS Side
    army AS Army OR NOTHING
    roads AS LIST OF City
END TYPE
REF TYPE Army
    aname AS STRING
    side AS Side
    supply AS LONG
    location AS City
END TYPE
REF TYPE Move
    army AS Army
    from_city AS City
    to_city AS City
    supply_before AS LONG
END TYPE

DIM SHARED cities AS LIST OF City, armies AS LIST OF Army, moves AS LIST OF Move
DIM game AS LONG, turn AS LONG
DIM a AS Army OR NOTHING, c AS City OR NOTHING
DIM kept AS LIST OF City
FOR game = 1 TO 2
    Setup
    PRINT "game"; game; "records"; live_refs&
    FOR turn = 1 TO 4
        PRINT "turn"; turn
        FOR EACH a IN armies
            March(a, turn)
        NEXT
        FOR EACH c IN cities
            Hold(c)
        NEXT
        Starve
    NEXT
    PRINT "moves"; moves.Count
    Undo(moves[moves.Count - 1])
    Report
    ' A copied list holds the same records.
    kept = cities
    kept[0].owner.cash += 1
    PRINT cities[0].owner.cash; kept.Find(cities[2]); kept.Count
    kept.Clear
    cities.Clear
    armies.Clear
    moves.Clear
    a = NOTHING: c = NOTHING
    collect
    PRINT "cleared"; live_refs&
NEXT
SYSTEM

SUB Setup
    DIM north AS Side = NEW Side(sname = "North", cash = 100)
    DIM south AS Side = NEW Side(sname = "South", cash = 60, is_computer = -1)
    cities = [NEW City(cname = "Cairo", owner = north), NEW City(cname = "Corinth", owner = south), _
        NEW City(cname = "Memphis", owner = south), NEW City(cname = "Vicksburg", owner = south)]
    DIM i AS LONG
    FOR i = 0 TO cities.Count - 1
        cities[i].place.x = 10 * i
        IF i > 0 THEN Join(cities[i - 1], cities[i])
    NEXT
    Join(cities[3], cities[0])
    Raise("Grant", north, cities[0], 9)
    Raise("Johnston", south, cities[2], 4)
END SUB

SUB Join (a AS City, b AS City)
    a.roads.Add(b)
    b.roads.Add(a)
END SUB

SUB Raise (n AS STRING, s AS Side, c AS City, supply AS LONG)
    c.army = NEW Army(aname = n, side = s, supply = supply, location = c)
    IF c.army <> NOTHING THEN armies.Add(c.army)
END SUB

SUB March (a AS Army, turn AS LONG)
    DIM here AS City = a.location
    DIM there AS City = here.roads[turn MOD here.roads.Count]
    IF there.army <> NOTHING THEN
        PRINT a.aname; " meets "; there.army.aname; " at "; there.cname
        there.army.supply -= 2
        EXIT SUB
    END IF
    moves.Add(NEW Move(army = a, from_city = here, to_city = there, supply_before = a.supply))
    here.army = NOTHING
    there.army = a
    a.location = there
    a.supply -= 1
    IF there.owner <> a.side THEN
        there.owner = a.side
        a.side.cash += 5
        PRINT a.aname; " takes "; there.cname; " at"; there.place.x
    END IF
END SUB

SUB Hold (c AS City)
    IF c.army <> NOTHING THEN
        c.army.supply -= 1
        PRINT $"{c.army.aname} holds {c.cname}; {c.owner.sname} has {c.owner.cash}"
    END IF
END SUB

' An army with no supply is gone: out of its city and out of the list.
SUB Starve
    DIM i AS LONG
    FOR i = armies.Count - 1 TO 0 STEP -1
        IF armies[i].supply <= 0 THEN
            PRINT armies[i].aname; " starves"
            armies[i].location.army = NOTHING
            armies.Remove(i)
        END IF
    NEXT
END SUB

SUB Undo (m AS Move)
    m.to_city.army = NOTHING
    m.from_city.army = m.army
    m.army.location = m.from_city
    m.army.supply = m.supply_before
END SUB

SUB Report
    DIM c AS City OR NOTHING
    FOR EACH c IN cities
        PRINT c.cname; " "; c.owner.sname;
        IF c.army <> NOTHING THEN PRINT " "; c.army.aname; c.army.supply; c.army.location = c;
        PRINT
    NEXT
END SUB
