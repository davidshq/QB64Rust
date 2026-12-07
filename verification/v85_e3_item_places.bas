$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): an item is a place (OpenSpec change lists-and-maps, task 4.1; spec
' language/collections "An item is a place": "A member of a record item", "A list of lists"; "The LIST and MAP
' types": "Nested types"; "A list literal": "A nested literal"; "A list and a map are values": "A nested list is
' copied too"). Members and operations through an item change the item in the list, not a copy: a record's
' member, an inner list's items and its operations, a statement that starts with an item and ends in an
' operation, and the parentheses after an operation's name as its first argument. A record, a list or a literal
' given to Add, Insert or an outer literal is copied in. Under RESUME NEXT a missing index on the way is error 9
' at its line, and the operation does nothing.
' QB64pe rejects the $EXTENSIONS line, so this program is judged by tests\verification\diverged.
ON ERROR GOTO handler
TYPE Person
    nm AS STRING
    age AS LONG
END TYPE
DIM people AS LIST OF Person
DIM p AS Person
p.nm = "Ann"
p.age = 39
people.Add p
people[0].age = 40
PRINT people[0].age; people[0].nm; p.age
people = [p, p]
people[1].nm = "Bob"
people.Insert 0, people[1]
PRINT people.Count; people[0].nm; people[1].nm; people[2].nm
DIM grid AS LIST OF LIST OF LONG
DIM row AS LIST OF LONG
grid.Add row
grid[0].Add 5
grid[0][0] = grid[0][0] + 1
PRINT grid[0][0]; row.Count
DIM index AS MAP OF STRING TO LIST OF STRING
grid = [[1, 2], [3]]
PRINT grid[0][1]; grid[1].Count
DIM copy AS LIST OF LIST OF LONG
grid = [[5]]
copy = grid
copy[0].Add 6
PRINT grid[0].Count; copy[0].Count
grid.Add [9, 7, 8]
grid[1].Insert (0), 4
grid[1].Sort
grid[1].Reverse
grid[1].Remove 3
PRINT grid[1].Count; grid[1][0]; grid[1][2]; grid[1].Find(8); grid[1].Has(4); grid[1].Has(5)
grid[1].Clear
grid[1].Add grid[0][0]
PRINT grid[1].Count; grid[1][0]
DIM deep AS LIST OF LIST OF LIST OF STRING
deep = [[["a", "b"]], [["c"]]]
deep[0][0].Add "z"
PRINT deep[0][0][2]; deep[1][0].Count; deep[0].Count
10 grid[5].Add 1: PRINT "same line"; grid.Count
20 PRINT "count"; grid[5].Count: PRINT "same line"
30 grid[5][0] = 1: PRINT "same line"; grid.Count
SYSTEM

handler:
PRINT "err"; ERR; "erl"; ERL
RESUME NEXT
