' TEST: check-fail
' Spec language/collections, "An item is a place" and "An operation is named after a dot", through an item (task
' 4.1 of lists-and-maps): an operation where a place is taken, no such operation, a member written as a statement,
' a value operation as a statement and a statement operation as a value, and values of the wrong type for Add,
' Insert and a nested literal.
$EXTENSIONS:COLLECTIONS
TYPE Person
    nm AS STRING
    age AS LONG
END TYPE
DIM people AS LIST OF Person
DIM grid AS LIST OF LIST OF LONG
DIM other AS LIST OF LIST OF INTEGER
DIM n AS LONG
grid[0].Count = 3
grid[0].Push 1
people[0].age 5
grid[0].Count
grid[0].Find(1)
n = grid[0].Clear
grid.Add 5
people.Add 3
grid.Add other
grid[0].Add "x"
people[0].Add 1
grid = [[1], ["a"]]
' A STRING * n member of an item to a STRING parameter, plainly and in parentheses: not supported yet (task 4.3).
TYPE Tag
    code AS STRING * 5
END TYPE
DIM tags AS LIST OF Tag
Bang tags[0].code
Bang (tags[0].code)

SUB Bang (s AS STRING)
END SUB
