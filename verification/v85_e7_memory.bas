$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): task 4.5 of OpenSpec change lists-and-maps (design D7, D15). Lists and maps of
' strings, records and nested lists are filled, copied, passed and freed in a loop, and the helper's counters
' (v85_lib/v85h.h) show that each item, list and map it made is freed once. A failed read under RESUME NEXT
' makes a zero item that is not freed (design D7), one each time. QB64pe rejects the $EXTENSIONS line, so this
' program is judged by tests\verification\diverged.
DECLARE LIBRARY "v85_lib/v85h"
    FUNCTION v85_items&& ()
    FUNCTION v85_colls&& ()
END DECLARE
TYPE Person
    nm AS STRING
    tags AS LIST OF STRING
END TYPE
DIM SHARED items0 AS _INTEGER64, colls0 AS _INTEGER64
items0 = v85_items: colls0 = v85_colls
FOR round = 1 TO 200
    Churn round
NEXT
PRINT "after the loop"; v85_items - items0; v85_colls - colls0
' Main's own lists: emptied, their items are freed; the lists stay until the program ends. The literal's
' temporary list is static in the main module, and keeps its 3 items until its next use.
DIM names AS LIST OF STRING
DIM ages AS MAP OF STRING TO LONG
items0 = v85_items: colls0 = v85_colls
names = ["Ann", "Bob", "Cy"]
ages["Ann"] = 30: ages["Bob"] = 41
PRINT "filled"; v85_items - items0
names.Clear
ages.Clear
PRINT "cleared"; v85_items - items0
' Failed reads under RESUME NEXT: each makes a zero item, which is not freed.
ON ERROR GOTO handler
items0 = v85_items
s$ = names[5] + names[6]
n = ages["Dee"]
PRINT "zero items"; v85_items - items0
SYSTEM

handler:
RESUME NEXT

SUB Churn (round)
    DIM l AS LIST OF STRING, c AS LIST OF STRING
    FOR i = 1 TO 10
        l.Add STR$(i * round)
    NEXT
    c = l
    c.Sort
    c.Remove 0
    l.Insert 3, "x"
    SWAP l, c
    Touch l[0]
    Keep (c)
    DIM people AS LIST OF Person, p AS Person
    p.nm = "Ann"
    p.tags = ["a", "b"]
    people.Add p
    people.Add p
    people[1].tags.Add "c"
    DIM other AS LIST OF Person
    other = people
    other.Remove 0
    DIM grid AS LIST OF LIST OF LONG
    grid = [[1, 2], [3]]
    grid[1].Add 4
    REDIM rows(0) AS LIST OF LONG
    grid.ToArray rows()
    grid.FromArray rows()
    DIM index AS MAP OF STRING TO LIST OF STRING, k AS LIST OF STRING
    index["a"] = ["apple"]
    index["b"] = []
    index["b"].Add "bee"
    index.Remove "a"
    k = index.Keys
    DIM copy AS MAP OF STRING TO LIST OF STRING
    copy = index
    copy["c"] = k
    DIM m AS MAP OF LONG TO Person
    m[round] = p
    m[round + 1] = people[1]
    m.Remove round
END SUB

SUB Touch (s AS STRING)
    s = s + "!"
END SUB

SUB Keep (l AS LIST OF STRING)
    l.Add "kept"
END SUB
