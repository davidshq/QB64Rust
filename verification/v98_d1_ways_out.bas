' Records released on each way out of a procedure, STATIC and CLEAR, lists, maps and lists of lists.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
' ways out, statics, clear, arrays, nested lists
DECLARE LIBRARY "v98_lib/refs"
    FUNCTION live_refs& ()
    SUB collect ()
END DECLARE
REF TYPE Side
    title AS STRING
    cash AS LONG
END TYPE
REF TYPE Node
    nxt AS Node OR NOTHING
    n AS LONG
    grid AS LIST OF LIST OF Node
END TYPE

DIM SHARED g AS Side OR NOTHING
DIM SHARED arr(5) AS Side OR NOTHING
DIM i AS LONG
ON ERROR GOTO h
FOR i = 1 TO 100
    Leaves(NEW Side(title = "L"))
back:
NEXT
PRINT "left"; live_refs&
FOR i = 1 TO 10: Early(i): NEXT
PRINT "early"; live_refs&
FOR i = 1 TO 3: Keeps: NEXT
PRINT "static"; live_refs&
PRINT Twice(NEW Side(cash = 4)).cash; live_refs&
PRINT live_refs&
arr(2) = NEW Side(title = "two", cash = 2)
Fill(arr())
PRINT "filled"; live_refs&
DIM e AS Side OR NOTHING = arr(2)
IF e <> NOTHING THEN PRINT e.title; e.cash
e = NOTHING
DIM k AS LIST OF Side
k = All(3)
PRINT k.Count; k[2].cash; live_refs&
k.Remove(0)
PRINT k.Count; k[0].cash; live_refs&
k.Insert(0, NEW Side(cash = 50))
k[1] = k[0]
PRINT k[1].cash; k.Has(k[0]); k.Find(k[2]); k.Has(NEW Side(cash = 50)); live_refs&
k.Clear
PRINT live_refs&
DIM m AS MAP OF STRING TO Side
m["a"] = NEW Side(title = "ma")
m["b"] = NEW Side(title = "mb")
m["a"].cash = 8
PRINT m["a"].title; m["a"].cash; m.Count; live_refs&
m["a"] = m["b"]
m.Remove("b")
PRINT m["a"].title; live_refs&
DIM mk AS STRING, sv AS Side OR NOTHING
FOR EACH mk IN m: PRINT mk; m[mk].title: NEXT
DIM nd AS Node OR NOTHING = NEW Node(n = 1)
IF nd <> NOTHING THEN
    DIM row AS LIST OF Node
    row.Add(nd): row.Add(NEW Node(n = 2, nxt = nd))
    nd.grid.Add(row): nd.grid.Add(row)
    row.Clear
    PRINT nd.grid[1][1].n; nd.grid[0][1].nxt = nd; live_refs&
    FOR EACH row IN nd.grid: PRINT row.Count;: NEXT
    PRINT
    row.Clear
END IF
nd = NOTHING
collect
PRINT "grid gone"; live_refs&
' first in the list, an early way out of FOR EACH
k.Add(NEW Side(cash = 1)): k.Add(NEW Side(cash = 2))
FOR EACH sv IN k
    IF sv.cash = 1 THEN EXIT FOR
NEXT
IF sv <> NOTHING THEN PRINT sv.cash
sv = NOTHING
k.Clear
PRINT live_refs&
CLEAR
PRINT "cleared"; live_refs&; g = NOTHING; m.Count
g = NEW Side(title = "again")
IF g <> NOTHING THEN PRINT g.title; live_refs&
SYSTEM
h:
IF ERR = 5 THEN RESUME back
PRINT "error"; ERR; _ERRORLINE
RESUME NEXT

SUB Leaves (s AS Side)
    DIM t AS Side = NEW Side(title = "T")
    s.cash = LEN(t.title) + Fails(NEW Side(cash = 3))
    PRINT "never"
END SUB
FUNCTION Fails (s AS Side) RETURNS LONG
    DIM u AS Side = NEW Side(title = "U")
    ERROR 5
    RETURN s.cash
END FUNCTION
SUB Early (n AS LONG)
    DIM t AS Side = NEW Side(cash = n)
    DO
        DIM u AS Side OR NOTHING = NEW Side(cash = n)
        IF t.cash > 3 THEN EXIT SUB
        t.cash = t.cash + 1
    LOOP
END SUB
SUB Keeps
    STATIC s AS Side OR NOTHING
    STATIC n AS LONG
    IF s = NOTHING THEN s = NEW Side(title = "kept")
    n = n + 1
    IF s <> NOTHING THEN s.cash = s.cash + n: PRINT s.cash;
    IF g = NOTHING THEN g = s
END SUB
FUNCTION Twice (s AS Side) RETURNS Side
    s.cash = s.cash * 2
    RETURN s
END FUNCTION
SUB Fill (a() AS Side OR NOTHING)
    DIM i AS LONG
    FOR i = 0 TO UBOUND(a)
        IF a(i) = NOTHING THEN a(i) = NEW Side(cash = i)
        DIM e AS Side OR NOTHING = a(i)
        IF e <> NOTHING THEN e.cash = e.cash + 10
    NEXT
END SUB
FUNCTION All (n AS LONG) RETURNS LIST OF Side
    DIM l AS LIST OF Side, i AS LONG
    FOR i = 1 TO n: l.Add(NEW Side(cash = i)): NEXT
    RETURN l
END FUNCTION
