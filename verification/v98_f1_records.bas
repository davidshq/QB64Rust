' Records of a plain TYPE that hold references, several results, and temporaries in each statement.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
$UNSTABLE:TYPEFIELDS
DECLARE LIBRARY "v98_lib/refs"
    FUNCTION live_refs& ()
    SUB collect ()
END DECLARE
REF TYPE Side
    title AS STRING
    cash AS LONG
END TYPE
TYPE Slot
    tag AS STRING
    who AS Side OR NOTHING
    many(2) AS Side OR NOTHING
    big(0) _DYNAMIC AS Side OR NOTHING
END TYPE
REF TYPE Board
    slots AS LIST OF Slot
    best AS Slot
    up AS Board OR NOTHING
END TYPE

DIM a AS Slot, b AS Slot, i AS LONG
a = MakeSlot("one")
PRINT a.tag; live_refs&; a.who = NOTHING
b = a
PRINT live_refs&; b.many(1) = a.many(1); b.big(2) = a.big(2)
REDIM b.big(1) AS Side OR NOTHING
PRINT live_refs&; b.big(1) = NOTHING
ERASE a.big
PRINT live_refs&
PRINT live_refs&
DIM bd AS Board OR NOTHING = NEW Board(best = a)
IF bd <> NOTHING THEN
    bd.up = bd
    bd.slots.Add(b)
    bd.slots[0].tag = "in"
    DIM x AS Side OR NOTHING = bd.slots[0].who
    IF x <> NOTHING THEN x.cash = 99
    x = bd.best.many(1)
    IF x <> NOTHING THEN x.cash = 5
    x = NOTHING
    IF b.who <> NOTHING THEN PRINT b.who.cash; b.tag; bd.slots[0].tag
END IF
DIM none AS Slot
a = none: b = none
PRINT live_refs&
bd = NOTHING: collect
PRINT live_refs&
DIM s AS Side = NEW Side(title = "s"), t AS Side = s
DIM n AS LONG
s, n = Two(7)
PRINT s.title; n; s = t; live_refs&
PRINT t = s; live_refs&
DIM mb AS Side OR NOTHING
mb = Maybe(0): PRINT mb = NOTHING;
mb = Maybe(1): PRINT mb = NOTHING; live_refs&
IF Maybe(0) = NOTHING THEN PRINT "nothing"
PRINT Total(ListOf(4)); live_refs&
FOR i = 1 TO Total(ListOf(2)): PRINT i;: NEXT: PRINT live_refs&
SELECT CASE Total(ListOf(3)): CASE 6: PRINT "six"; live_refs&: END SELECT
WHILE Total(ListOf(n)) > 10: n = n - 1: WEND: PRINT n; live_refs&
IF Total([s, t, s]) > 0 THEN PRINT "literal"; live_refs&
$CHECKING:OFF
t = NEW Side(title = "unchecked", cash = 1)
t.cash = t.cash + 1
IF t <> s THEN PRINT t.title; t.cash; live_refs&
$CHECKING:ON
ON TIMER(0.05) Tick
TIMER ON
DIM SHARED ticks AS LONG
DO: t = NEW Side(title = "spin"): LOOP UNTIL ticks > 3
TIMER OFF
PRINT "ticked"; live_refs&
SYSTEM

SUB Tick
    DIM q AS Side = NEW Side(title = "tick")
    ticks = ticks + LEN(q.title) \ 4
END SUB
FUNCTION MakeSlot (tag AS STRING) RETURNS Slot
    DIM s AS Slot
    s.tag = tag
    s.who = NEW Side(title = tag)
    s.many(1) = NEW Side(title = "m")
    REDIM s.big(3) AS Side OR NOTHING
    s.big(2) = s.who
    s.big(3) = NEW Side(title = "big")
    RETURN s
END FUNCTION
FUNCTION Two (n AS LONG) RETURNS (w AS Side, m AS LONG)
    RETURN NEW Side(title = "two"), n
END FUNCTION
FUNCTION Maybe (n AS LONG) RETURNS Side OR NOTHING
    IF n THEN RETURN NEW Side(title = "maybe")
    RETURN NOTHING
END FUNCTION
FUNCTION ListOf (n AS LONG) RETURNS LIST OF Side
    DIM l AS LIST OF Side, i AS LONG
    FOR i = 1 TO n: l.Add(NEW Side(cash = i)): NEXT
    RETURN l
END FUNCTION
FUNCTION Total (l AS LIST OF Side) RETURNS LONG
    DIM s AS Side OR NOTHING, n AS LONG
    FOR EACH s IN l: n = n + s.cash + 1 - 1: NEXT
    RETURN n
END FUNCTION
