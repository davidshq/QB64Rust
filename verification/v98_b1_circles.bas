' Circles, trees and a long chain of shared records, and how many are alive after a collection.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
' circles, trees, chains, maps, plain records, arrays
DECLARE LIBRARY "v98_lib/refs"
    FUNCTION live_refs& ()
    SUB collect ()
END DECLARE

REF TYPE City
    cname AS STRING
    army AS Army OR NOTHING
END TYPE
REF TYPE Army
    supply AS LONG
    home AS City
END TYPE
REF TYPE Pane
    title AS STRING
    parent AS Pane OR NOTHING
    children AS LIST OF Pane
    byname AS MAP OF STRING TO Pane
END TYPE
REF TYPE Side
    title AS STRING
    cash AS LONG
END TYPE
TYPE Order
    n AS LONG
    dest AS City OR NOTHING
    note AS STRING
END TYPE
REF TYPE Holder
    o AS Order
    s AS LIST OF Order
END TYPE
REF TYPE Link
    nxt AS Link OR NOTHING
    n AS LONG
END TYPE

DIM i AS LONG
FOR i = 1 TO 1000: OneSide: NEXT
PRINT "sides"; live_refs&

FOR i = 1 TO 5000: Ring: NEXT
PRINT "circles before"; live_refs&
collect
PRINT "circles after"; live_refs&
FOR i = 1 TO 100000: Ring: NEXT
PRINT "bounded"; live_refs& < 50000
collect
PRINT "circles after"; live_refs&

DIM root AS Pane OR NOTHING = NEW Pane(title = "root")
DIM w AS Pane OR NOTHING
IF root <> NOTHING THEN Grow(root, 3)
PRINT "tree"; live_refs&
IF root <> NOTHING THEN
    w = root.children[1].children[0]
    root.byname["first"] = root.children[0]
    PRINT root.byname["first"].title
END IF
DO WHILE w <> NOTHING
    PRINT w.title; " ";
    w = w.parent
LOOP
PRINT
root = NOTHING
PRINT "dropped"; live_refs&
collect
PRINT "collected"; live_refs&

DIM head AS Link OR NOTHING
FOR i = 1 TO 1000000
    head = NEW Link(nxt = head, n = i)
NEXT
PRINT "chain"; live_refs&
IF head <> NOTHING THEN PRINT head.n
head = NOTHING
PRINT "chain gone"; live_refs&

' plain records with a reference
DIM o AS Order, p AS Order
o.n = 1: o.note = "go": o.dest = NEW City(cname = "York")
p = o
PRINT "orders"; live_refs&; p.dest = o.dest; p.note
o.dest = NOTHING
PRINT live_refs&; p.dest = NOTHING
p = o
PRINT live_refs&
DIM h AS Holder OR NOTHING = NEW Holder
IF h <> NOTHING THEN
    p.dest = NEW City(cname = "Bath")
    h.o = p
    h.s.Add(p): h.s.Add(p)
    p.dest = NOTHING
    PRINT "held"; live_refs&; h.s.Count; h.s[1].n; h.o.note
    DIM q AS Order
    q = h.s[0]
    IF q.dest <> NOTHING THEN PRINT q.dest.cname
    q.dest = NOTHING
END IF
h = NOTHING
PRINT live_refs&

' arrays
DIM a(3) AS Side OR NOTHING
REDIM b(3) AS Side OR NOTHING
FOR i = 0 TO 3
    a(i) = NEW Side(title = "a" + _TOSTR$(i)): b(i) = NEW Side(cash = i)
NEXT
PRINT "arrays"; live_refs&
b(2) = a(1)
PRINT live_refs&
REDIM _PRESERVE b(1) AS Side OR NOTHING
PRINT live_refs&; b(1) <> NOTHING
REDIM b(5) AS Side OR NOTHING
PRINT live_refs&; b(1) = NOTHING
ERASE a
PRINT live_refs&; a(1) = NOTHING
SYSTEM

SUB OneSide
    DIM s AS Side = NEW Side(title = "A")
    s.cash = 3
END SUB

SUB Ring
    DIM c AS City = NEW City(cname = "C")
    c.army = NEW Army(supply = 1, home = c)
END SUB

SUB Grow (w AS Pane, depth AS LONG)
    IF depth = 0 THEN EXIT SUB
    DIM k AS LONG
    FOR k = 0 TO 2
        w.children.Add(NEW Pane(title = w.title + _TOSTR$(k), parent = w))
        Grow(w.children[k], depth - 1)
    NEXT
END SUB
