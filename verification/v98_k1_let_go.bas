' Records let go while a statement still uses them: by the copy of a list they hold, and by a FUNCTION in an index, a
' key or the rest of an expression. Then the list that `Values` makes, which keeps no record.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
$UNSTABLE:TYPEFIELDS
DECLARE LIBRARY "v98_lib/refs"
    FUNCTION live_refs& ()
    SUB collect ()
END DECLARE
TYPE Grid
    cells(3) AS LONG
    names(3) AS STRING
    _DYNAMIC more(3) AS LONG
END TYPE
REF TYPE Node
    n AS LONG
    s AS STRING
    g AS Grid
    kids AS LIST OF Node
    words AS LIST OF STRING
    byname AS MAP OF STRING TO Node
    rows AS MAP OF STRING TO LIST OF LONG
END TYPE
' The first list type of the program holds no record.
DIM nums AS LIST OF LONG
DIM i AS LONG
DIM SHARED held AS Node OR NOTHING

' A list becomes the list of one of its own items.
DIM nodes AS LIST OF Node
nodes.Add(Tree(5))
nodes = nodes[0].kids
PRINT "list"; nodes.Count;
FOR i = 0 TO nodes.Count - 1: PRINT nodes[i].n;: NEXT
PRINT live_refs&
nodes.Clear
DIM c AS Node = NEW Node
c.kids.Add(Tree(3))
c.kids = c.kids[0].kids
PRINT "field"; c.kids.Count; c.kids[0].n; c.kids[2].n; live_refs&
' The same of a map.
c.byname["a"] = NEW Node
c.byname["a"].byname["x"] = NEW Node(n = 7)
c.byname["a"].byname["y"] = NEW Node(n = 8)
c.byname = c.byname["a"].byname
PRINT "map"; c.byname.Count; c.byname["x"].n; c.byname["y"].n; live_refs&
c = NEW Node
PRINT "left"; live_refs&

' A FUNCTION in an index or a key lets the record go.
held = Tree(50)
IF held <> NOTHING THEN PRINT "index"; held.kids[DropN(3)].n; held = NOTHING
held = Tree(50)
IF held <> NOTHING THEN PRINT "key"; held.byname["k" + Drop$].n; held = NOTHING
held = Tree(50)
IF held <> NOTHING THEN PRINT "cell"; held.g.cells(DropN(2)); held = NOTHING
held = Tree(50)
IF held <> NOTHING THEN PRINT "has"; held.kids.Has(Other); held = NOTHING
held = Tree(50)
DIM lists AS MAP OF STRING TO LIST OF Node
IF held <> NOTHING THEN lists["k" + Drop$] = held.kids
PRINT "copy"; lists["k1"].Count; lists["k1"][49].n; live_refs&
lists.Clear
held = Tree(50)
IF held <> NOTHING THEN PRINT "more"; held.g.more(DropN(2)); held = NOTHING
held = Tree(50)
DIM plain(3) AS LONG
IF held <> NOTHING THEN _ARRAYCOPY held.g.more(DropN(1) TO 2) TO plain(1)
PRINT "range"; plain(1); plain(2); live_refs&
' A whole list stored under a key: the copy goes into the record that is let go.
held = Tree(50)
nums.Add(5)
IF held <> NOTHING THEN held.rows["k" + Drop$] = nums
PRINT "store"; nums.Count; live_refs&
' A list copied for a call, before a later argument lets the record go; and a literal in its place.
held = Tree(50)
IF held <> NOTHING THEN Total((held.rows["k1"]), DropN(1))
Total([1, 2, 3], DropN(1))

' A string of the record, with a FUNCTION after it that lets the record go.
held = Tree(1)
IF held <> NOTHING THEN PRINT "field "; held.s + Drop$
held = Tree(1)
IF held <> NOTHING THEN PRINT "item "; held.words[0] + Drop$
held = Tree(1)
IF held <> NOTHING THEN PRINT "member "; held.g.names(1) + Drop$
held = Tree(1)
IF held <> NOTHING THEN PRINT "same"; held.s = "a string of the tree" + LEFT$(Drop$, 0)
held = Tree(1)
IF held <> NOTHING THEN PRINT "before"; held.s < Drop$
held = Tree(1)
IF held <> NOTHING THEN Show(held.s, Drop$)
PRINT "left"; live_refs&

' The list of a map's values is no place of the program's.
DIM m AS MAP OF STRING TO Node
m["a"] = NEW Node(n = 1)
m["b"] = NEW Node(n = 2)
nodes = m.Values
PRINT "values"; nodes.Count; nodes[1].n; live_refs&
nodes.Clear
m.Clear
PRINT "left"; live_refs&
SYSTEM

' A record with `count` kids, a word, a name in its map, and its cells and names set.
FUNCTION Tree (count AS LONG) RETURNS Node
    DIM t AS Node = NEW Node(n = 100, s = "a string of the tree")
    DIM i AS LONG
    FOR i = 1 TO count
        t.kids.Add(NEW Node(n = 10 + i, s = "kid"))
    NEXT
    t.words.Add("a word of the tree")
    t.byname["k1"] = NEW Node(n = 77)
    t.g.cells(2) = 22
    t.g.names(1) = "a name of the tree"
    t.g.more(1) = 31: t.g.more(2) = 32
    t.rows["k1"] = [40, 2]
    Tree = t
END FUNCTION

' Lets go of the record in `held`, then takes memory of about its size, so that a use of what was freed shows.
SUB LetGo
    DIM x AS LIST OF STRING, i AS LONG
    held = NOTHING
    FOR i = 1 TO 200
        x.Add(STRING$(20, "X"))
    NEXT
END SUB

FUNCTION DropN& (v AS LONG)
    LetGo
    DropN& = v
END FUNCTION

FUNCTION Drop$
    LetGo
    Drop$ = "1"
END FUNCTION

FUNCTION Other RETURNS Node
    LetGo
    Other = NEW Node
END FUNCTION

SUB Total (items AS LIST OF LONG, more AS LONG)
    DIM sum AS LONG, i AS LONG
    FOR i = 0 TO items.Count - 1: sum = sum + items[i]: NEXT
    PRINT "total"; sum; more; live_refs&
END SUB

SUB Show (a AS STRING, b AS STRING)
    PRINT "passed "; a; b
END SUB
