$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-09): an item given to an operation of its own list or map (spec language/collections,
' "Adding and removing a list's items": a copy of the item is added). The copy is made before the list grows:
' the list's items may move to new memory as it grows, and the item with them. 0.6.0's candidate copied after
' growing, so `people.Add people[0]` read freed memory: a crash on Windows here, an empty name on Linux
' (v85_e3 line 26). Each list and map grows 200 times, with a string made between, and every item is checked.
' QB64pe rejects the $EXTENSIONS line, so this program is judged by tests\verification\diverged.
TYPE Person
    nm AS STRING
    age AS LONG
END TYPE
DIM names AS LIST OF STRING
names.Add "first item, long enough to need its own block"
FOR i = 1 TO 200
    names.Insert 0, names[names.Count - 1]
    junk$ = STRING$(64, 65 + (i MOD 26))
NEXT
bad = 0
FOR i = 0 TO names.Count - 1
    IF names[i] <> "first item, long enough to need its own block" THEN bad = bad + 1
NEXT
PRINT "list of strings, Insert:"; names.Count; bad
DIM people AS LIST OF Person
DIM p AS Person
p.nm = "Ann"
p.age = 40
people.Add p
FOR i = 1 TO 200
    people.Add people[0]
    junk$ = STRING$(64, 65 + (i MOD 26))
NEXT
bad = 0
FOR i = 0 TO people.Count - 1
    IF people[i].nm <> "Ann" OR people[i].age <> 40 THEN bad = bad + 1
NEXT
PRINT "list of records, Add:"; people.Count; bad
DIM grid AS LIST OF LIST OF STRING
grid = [["y", "z"]]
FOR i = 1 TO 200
    grid.Add grid[0]
NEXT
bad = 0
FOR i = 0 TO grid.Count - 1
    IF grid[i].Count <> 2 THEN bad = bad + 1 ELSE IF grid[i][1] <> "z" THEN bad = bad + 1
NEXT
PRINT "list of lists, Add:"; grid.Count; bad
DIM m AS MAP OF LONG TO STRING
m[0] = "zero value, long enough to need its own block"
FOR i = 1 TO 200
    m[i] = m[0]
    junk$ = STRING$(64, 65 + (i MOD 26))
NEXT
bad = 0
FOR i = 0 TO 200
    IF m[i] <> "zero value, long enough to need its own block" THEN bad = bad + 1
NEXT
PRINT "map of strings, a new key:"; m.Count; bad
DIM pm AS MAP OF LONG TO Person
pm[0] = p
FOR i = 1 TO 200
    pm[i] = pm[0]
    junk$ = STRING$(64, 65 + (i MOD 26))
NEXT
bad = 0
FOR i = 0 TO 200
    IF pm[i].nm <> "Ann" THEN bad = bad + 1
NEXT
PRINT "map of records, a new key:"; pm.Count; bad
DIM ml AS MAP OF LONG TO LIST OF STRING
ml[0] = ["x"]
FOR i = 1 TO 200
    ml[i] = ml[0]
NEXT
bad = 0
FOR i = 0 TO 200
    IF ml[i].Count <> 1 THEN bad = bad + 1
NEXT
PRINT "map of lists, a new key:"; ml.Count; bad
SYSTEM
