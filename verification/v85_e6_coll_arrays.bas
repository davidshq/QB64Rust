$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): what task 4.4 of OpenSpec change lists-and-maps has built so far (design D4): an
' array of lists, through REDIM, REDIM _PRESERVE, ERASE and an array parameter; a local array of
' lists, new on each call; a record with a list member, copied whole and as a list's item; ToArray and FromArray of
' a list of lists. QB64pe rejects the $EXTENSIONS line, so this program is judged by tests\verification\diverged.
TYPE Team
    nm AS STRING
    members AS LIST OF STRING
END TYPE
' An array of lists: each element its own empty list.
REDIM rows(2) AS LIST OF LONG
rows(1).Add 5
rows(1).Add 6
PRINT rows(0).Count; rows(1).Count; rows(1)[1]
rows(2).Add 7
' REDIM _PRESERVE keeps the lists, and the new elements are empty lists.
REDIM _PRESERVE rows(4) AS LIST OF LONG
PRINT rows(1).Count; rows(2).Count; rows(4).Count
' An array parameter: the SUB changes the caller's lists.
AddAll rows()
PRINT rows(0).Count; rows(4).Count; rows(4)[0]
' REDIM without _PRESERVE: empty lists.
REDIM rows(1) AS LIST OF LONG
PRINT rows(0).Count; rows(1).Count
ERASE rows
PRINT "erased"
' A local array of lists is new on each call.
Fresh
Fresh
' A record with a list member: a copy holds a list of its own.
DIM t AS Team
t.nm = "A"
t.members.Add "Ann"
DIM c AS Team
c = t
c.members.Add "Bob"
PRINT t.members.Count; c.members.Count; c.members[1]
' A list of such records: the item holds its own list too.
DIM teams AS LIST OF Team
teams.Add t
teams[0].members.Add "Cy"
PRINT teams[0].members.Count; t.members.Count; teams[0].nm
' ToArray and FromArray of a list of lists: each a copy.
DIM ll AS LIST OF LIST OF LONG
ll = [[1, 2], [3]]
REDIM arr(0) AS LIST OF LONG
ll.ToArray arr()
arr(1).Add 9
PRINT UBOUND(arr); arr(0).Count; arr(1).Count; ll[1].Count
DIM back AS LIST OF LIST OF LONG
back.FromArray arr()
PRINT back.Count; back[1].Count; back[1][1]
SYSTEM

SUB AddAll (a() AS LIST OF LONG)
    FOR i = LBOUND(a) TO UBOUND(a)
        a(i).Add i
    NEXT
END SUB

SUB Fresh
    DIM l(1) AS LIST OF LONG
    l(1).Add 1
    PRINT "fresh"; l(0).Count; l(1).Count
END SUB
