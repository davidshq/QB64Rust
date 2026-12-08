$EXTENSIONS:COLLECTIONS,ENUM
$CONSOLE:ONLY
' Verification (2026-12-07): maps (OpenSpec change lists-and-maps, task 4.2; spec language/collections "A map's
' values by key": "Add, replace and read", "A key that is not there", "Counting"; "A map's operations": "Has and
' Remove", "Removing a key that is not there", "Keys and Values", "Keys is a copy"; "A map keeps the order its
' keys were added in": "Replacing keeps the position", "Removed and added again"; "What may be a key": "A key of
' each kind", "Letter case counts"; "An item is a place": "A map of lists", "An operation on a key that is not
' there"; "An operation's error behaves as a built-in function's": "RESUME NEXT after a missing key"). Also a map
' is a value: a copy is its own, SWAP (also of a SUB's parameter, as v85_d8 does for lists), a SUB changes the
' caller's map and one in parentheses a copy. Removing 38 of 42 keys packs the entries and keeps their order.
' A map of records: a record copied to a new key of the same map, and a missing key on the right of a store adds
' no key on the left, for a record as for a number.
' QB64pe rejects the $EXTENSIONS line, so this program is judged by tests\verification\diverged.
ON ERROR GOTO handler
ENUM Hue
    Red
    Green
END ENUM
TYPE Pet
    nm AS STRING
    age AS LONG
END TYPE
DIM ages AS MAP OF STRING TO LONG
ages["Ann"] = 30
ages["Ann"] = 31
PRINT ages.Count; ages["Ann"]
PRINT ages.Has("ANN"); ages.Has("Ann")
10 PRINT "read"; ages["Bob"]: PRINT "same line"
20 n = ages["Bob"] + 1: PRINT "n"; n
ages["Bob"] = 41
ages.Remove "Ann"
PRINT ages.Has("Ann"); ages.Count
30 ages.Remove "Zed": PRINT "count"; ages.Count
DIM k AS LIST OF STRING
DIM v AS LIST OF LONG
ages["Cy"] = 7
k = ages.Keys
v = ages.Values
PRINT k[0]; v[0]; k.Count; k[1]; v[1]
k.Clear
PRINT ages.Count
' A key of each kind.
DIM b AS MAP OF LONG TO STRING
b[5] = "five"
b[-1] = "minus"
b[5.4] = "rounded"
PRINT b[5]; b[-1]; b.Count
DIM c AS MAP OF Hue TO STRING
c[Hue.Green] = "g"
PRINT c[Hue.Green]; c.Has(Hue.Red); c.Has(Hue.Green)
' The order of the keys.
DIM m AS MAP OF STRING TO LONG
m["b"] = 1
m["a"] = 2
m["b"] = 3
k = m.Keys
PRINT k[0]; k[1]; m["b"]
m.Remove "b"
m["b"] = 4
k = m.Keys
PRINT k[0]; k[1]
FOR i = 1 TO 40
    m["k" + LTRIM$(STR$(i))] = i
NEXT
FOR i = 1 TO 38
    m.Remove "k" + LTRIM$(STR$(i))
NEXT
k = m.Keys
v = m.Values
PRINT m.Count; k[0]; k[1]; k[2]; k[3]; v[3]; m["k40"]
m.Clear
PRINT m.Count
' A map of lists.
DIM index AS MAP OF STRING TO LIST OF STRING
index["a"] = []
index["a"].Add "apple"
index["a"].Add "avocado"
PRINT index["a"].Count; index["a"][1]
40 index["b"].Add "bee": PRINT "has"; index.Has("b"); index.Count
' Counting.
DIM counts AS MAP OF STRING TO LONG
DIM words AS LIST OF STRING
words = ["a", "b", "a"]
FOR i = 0 TO words.Count - 1
    w$ = words[i]
    IF NOT counts.Has(w$) THEN counts[w$] = 0
    counts[w$] = counts[w$] + 1
NEXT
PRINT counts["a"]; counts["b"]
' A map is a value.
50 ages["Dee"] = Side&(7): PRINT "count"; ages.Count; ages["Dee"]
DIM copy AS MAP OF STRING TO LONG
copy = ages
copy["Z"] = 1
PRINT ages.Count; copy.Count
DIM other AS MAP OF STRING TO LONG
other["only"] = 1
SWAP copy, other
PRINT copy.Count; other.Count
Fill copy
PRINT copy.Count
Fill (copy)
PRINT copy.Count
SwapIn copy, other
PRINT copy.Count; other.Count
' A map of records.
DIM pets AS MAP OF STRING TO Pet
DIM pp AS Pet
pp.nm = "Rex": pp.age = 3
pets["a"] = pp
FOR i = 1 TO 20
    pets["k" + LTRIM$(STR$(i))] = pets["a"]
NEXT
PRINT pets.Count; pets["k20"].nm; pets["k20"].age
' A member stored through a map's item changes the record in the map.
pets["k20"].age = 9
PRINT pets["k20"].age; pets["a"].age
60pets["new"] = pets["missing"]: PRINT "has"; pets.Has("new"); pets.Count
70 ages["new"] = ages["missing"]: PRINT "has"; ages.Has("new")
SYSTEM

handler:
PRINT "err"; ERR; "erl"; ERL
RESUME NEXT

SUB Fill (t AS MAP OF STRING TO LONG)
    t["fill" + LTRIM$(STR$(t.Count))] = 1
END SUB

SUB SwapIn (t AS MAP OF STRING TO LONG, o AS MAP OF STRING TO LONG)
    SWAP t, o
END SUB

FUNCTION Side& (x AS LONG)
    PRINT "side"; x
    Side& = x
END FUNCTION
