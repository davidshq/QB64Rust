$UNSTABLE:TYPEFIELDS
$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-19): a whole member array of an item passed to an array parameter (spec
' language/collections, "An item as an argument"). The SUB gets a copy of the elements, which is stored back
' through the same index when the call returns. The list may grow during the call, in a FUNCTION of another
' argument or in the SUB itself. When the item is gone after the call, error 9 is raised at the call's line. A
' missing index raises error 9 and the SUB is not entered. A _DYNAMIC member array is copied with its bounds,
' and a REDIM in the SUB is stored back. Before the fix the SUB got the item's own memory, which the list had
' freed. QB64pe rejects the $EXTENSIONS line, so this program is judged by its output in
' tests\verification\diverged.
TYPE Person
    nm AS STRING
    scores(0 TO 2) AS LONG
    tags(1 TO 2) AS STRING
    v(2) _DYNAMIC AS LONG
END TYPE
TYPE Team
    lead AS Person
END TYPE
DIM SHARED people AS LIST OF Person, teams AS MAP OF STRING TO Team
DIM one AS Person, t AS Team
one.scores(0) = 10: one.scores(1) = 20: one.scores(2) = 30
one.tags(1) = "p": one.tags(2) = "q"
one.v(1) = 5
people.Add one
ON ERROR GOTO oops

' The SUB changes an element, while a FUNCTION of the next argument adds 100 items.
Cells people[0].scores(), Grow(1)
PRINT "1:"; people.Count; people[0].scores(0); people[0].scores(1); people[0].scores(2); people[1].scores(1)

' Strings, and the SUB itself adds to the list.
Tags people[0].tags()
PRINT "2: "; people[0].tags(1); " "; people[0].tags(2); people.Count; people[101].tags(1)

' A _DYNAMIC member array: its elements, and a REDIM in the SUB.
Wider people[0].v()
PRINT "3:"; UBOUND(people[0].v); people[0].v(1); people[0].v(5)

' A member array two members down, in a map's item.
t.lead = one
teams["red"] = t
Cells teams["red"].lead.scores(), 7
PRINT "4:"; teams["red"].lead.scores(1); t.lead.scores(1)

' The index is found once, though the SUB changes the variable that held it.
DIM SHARED at AS LONG
at = 0
Move people[at].scores()
PRINT "5:"; at; people[0].scores(0); people[1].scores(0)

' A missing index: error 9, and the SUB is not entered.
Cells people[500].scores(), 1
PRINT "6: after"

' The SUB removes the item: it works on its copy, and error 9 is raised at the call's line.
Wipe people[0].scores()
PRINT "7:"; people.Count
people.Add one
Narrow people[0].v()
PRINT "8:"; people.Count
SYSTEM

oops:
PRINT "error"; ERR; "at line"; _ERRORLINE
RESUME NEXT

SUB Cells (a() AS LONG, n AS LONG)
    a(1) = a(1) + n
    PRINT "Cells:"; LBOUND(a); UBOUND(a); a(0); a(1); a(2)
END SUB

SUB Tags (s() AS STRING)
    s(1) = s(1) + "!"
    s(2) = "a text long enough to need storage of its own: " + s(2)
    people.Add people[0]
END SUB

SUB Wider (d() AS LONG)
    REDIM _PRESERVE d(0 TO 5) AS LONG
    d(5) = 55
    people.Add people[0]
END SUB

SUB Move (a() AS LONG)
    at = 1
    a(0) = a(0) + 1
END SUB

SUB Wipe (a() AS LONG)
    people.Clear
    a(2) = 7
    PRINT "Wipe:"; a(0); a(2)
END SUB

SUB Narrow (d() AS LONG)
    people.Clear
    REDIM d(0 TO 1) AS LONG
    d(1) = 9
    PRINT "Narrow:"; UBOUND(d); d(1)
END SUB

FUNCTION Grow& (x AS LONG)
    DIM more AS Person, i AS LONG
    FOR i = 1 TO 100
        people.Add more
    NEXT
    Grow& = x
END FUNCTION
