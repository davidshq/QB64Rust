$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): FOR EACH over a list or a map (OpenSpec change lists-and-maps, task 5.1; spec
' language/collections "FOR EACH over a list or a map": "A list's items", "A map's keys", "Items added in the
' body", "The variable is a copy", "An empty list", "After the last pass", "A literal"; "An operation is used on a
' place": "Keys of a map, used directly"). Also a list of records, of lists, an item and a member after IN, EXIT
' FOR, a nested loop over the same list, NEXT with the variable, a list of numbers into a variable of another
' number type, and the loop in a SUB. QB64pe rejects the $EXTENSIONS line, so this program is judged by
' tests\verification\diverged.
TYPE Person
    nm AS STRING
    age AS LONG
END TYPE
DIM names AS LIST OF STRING
DIM n AS STRING
names = ["Ann", "Bob"]
FOR EACH n IN names: PRINT n: NEXT
PRINT "after "; n
DIM ages AS MAP OF STRING TO LONG
DIM k AS STRING
ages["Bob"] = 41
ages["Ann"] = 30
FOR EACH k IN ages: PRINT k; ages[k]: NEXT
FOR EACH k IN ages.Keys: PRINT k;: NEXT
PRINT
DIM nums AS LIST OF LONG
DIM v AS LONG
nums = [1, 2]
FOR EACH v IN nums: nums.Add v * 10: NEXT
PRINT nums.Count
FOR EACH v IN nums: v = 0: NEXT
PRINT nums[0]
DIM empty AS LIST OF LONG
v = 9
FOR EACH v IN empty: PRINT "in": NEXT
PRINT v
FOR EACH v IN [3, 1, 2]: PRINT v;: NEXT
PRINT
' A number list into a DOUBLE variable, as an assignment converts it.
DIM d AS DOUBLE
FOR EACH d IN nums: PRINT d / 4;: NEXT
PRINT
' A list of records, and a list of lists.
DIM people AS LIST OF Person, p AS Person
p.nm = "Cy": p.age = 7
people.Add p
p.nm = "Di": p.age = 9
people.Add p
FOR EACH p IN people: PRINT p.nm; p.age: NEXT
DIM grid AS LIST OF LIST OF LONG, row AS LIST OF LONG
grid = [[1, 2], [3]]
FOR EACH row IN grid: PRINT row.Count;: NEXT
PRINT
' An item and a member after IN.
FOR EACH v IN grid[0]: PRINT v;: NEXT
PRINT
TYPE Team
    members AS LIST OF STRING
END TYPE
DIM t AS Team
t.members = ["x", "y", "z"]
FOR EACH n IN t.members: PRINT n;: NEXT
PRINT
' EXIT FOR leaves the variable at the item of that pass; a nested loop over the same list; NEXT names the variable.
FOR EACH n IN names
    IF n = "Ann" THEN EXIT FOR
NEXT n
PRINT "left at "; n
DIM m AS STRING
FOR EACH n IN names
    FOR EACH m IN names
        PRINT n; m; " ";
    NEXT
NEXT
PRINT
Twice names
Twice names
SYSTEM

SUB Twice (l AS LIST OF STRING)
    DIM s AS STRING
    FOR EACH s IN l
        PRINT s; s;
    NEXT
    PRINT
END SUB
