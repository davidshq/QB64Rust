$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): an item as an argument (OpenSpec change lists-and-maps, design D8, spec
' language/collections "An item as an argument": "The SUB changes an item", "In parentheses", "The item is removed
' during the call"). QB64pe rejects the $EXTENSIONS line, so this program is judged by tests\verification\diverged.
ON ERROR GOTO handler
TYPE Person
    nm AS STRING
    age AS LONG
END TYPE
' A member whose type is no list's item type in this program, at two depths (a C++ build failure once).
TYPE Spot
    x AS _INTEGER64
END TYPE
TYPE Unit
    price AS SINGLE
    at AS Spot
END TYPE
DIM SHARED nums AS LIST OF LONG
DIM people AS LIST OF Person
DIM one AS Person
one.nm = "Ann": one.age = 40
people.Add one

' The SUB changes an item: the copy is stored back.
Older people[0]
PRINT people[0].age
' In parentheses: a copy, not stored back.
Older (people[0])
PRINT people[0].age
' A member of an item, a string item, and a list's item that is itself a list.
Bump people[0].age
PRINT people[0].age
DIM s AS LIST OF STRING
s.Add "a"
AddBang s[0]
PRINT s[0]
DIM ll AS LIST OF LIST OF LONG
DIM inner AS LIST OF LONG
ll.Add inner
Grow ll[0]
PRINT ll[0].Count

' A map's item, to a SUB and to a FUNCTION in an expression: stored back before the rest is read.
DIM ages AS MAP OF STRING TO LONG
ages["Bob"] = 7
Bump ages["Bob"]
PRINT ages["Bob"]
PRINT Twice(ages["Bob"]); ages["Bob"]

' A member of a record item, and a member of a record inside one, of types no list holds.
DIM units AS LIST OF Unit
DIM u AS Unit
u.price = 1.5: u.at.x = 3
units.Add u
Raise units[0].price
Move units[0].at.x
PRINT units[0].price; units[0].at.x

' The index is found once: the SUB changes the variable it came from, and the copy goes back to item 0.
DIM SHARED k AS LONG
nums.Add 1
nums.Add 2
k = 0
Shift nums[k]
PRINT nums[0]; nums[1]; k

' The item is removed during the call: error 9 at the line of the call.
nums.Clear
nums.Add 5
Drop nums[0]
PRINT "count"; nums.Count
' A missing index: error 9, and the SUB is not entered.
Bump nums[3]
PRINT "after"
SYSTEM

handler:
PRINT "error"; ERR; "at"; _ERRORLINE
RESUME NEXT

SUB Older (p AS Person)
    p.age = p.age + 1
END SUB

SUB Bump (n AS LONG)
    PRINT "bump"; n
    n = n + 1
END SUB

SUB Raise (p AS SINGLE)
    p = p * 2
END SUB

SUB Move (x AS _INTEGER64)
    x = x + 10
END SUB

SUB AddBang (t AS STRING)
    t = t + "!"
END SUB

SUB Grow (l AS LIST OF LONG)
    l.Add 1
    l.Add 2
END SUB

SUB Shift (n AS LONG)
    k = 1
    n = n + 100
END SUB

SUB Drop (n AS LONG)
    nums.Clear
    n = 9
END SUB

FUNCTION Twice& (n AS LONG)
    n = n * 2
    Twice& = n
END FUNCTION
