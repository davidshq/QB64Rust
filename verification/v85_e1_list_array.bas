$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): a list and an array (OpenSpec change lists-and-maps, spec language/collections "A list
' and an array": "From an array", "To an array", "An empty list", "An array not allocated"). QB64pe rejects the
' $EXTENSIONS line, so this program is judged by tests\verification\diverged.
ON ERROR GOTO handler
DIM l AS LIST OF LONG
DIM s AS LIST OF STRING
DIM f AS LIST OF _FLOAT
DIM a(1 TO 3) AS LONG

' From an array: the items are the elements, in order, and replace the list's own.
l.Add 99
a(1) = 5: a(2) = 6: a(3) = 7
l.FromArray a()
PRINT l.Count; l[0]; l[2]
' The items are copies.
a(1) = 50
PRINT l[0]

' To an array: bounds 0 to the count less one, as REDIM gives.
s.Add "x"
s.Add "y"
REDIM w$(5)
s.ToArray w$()
PRINT LBOUND(w$); UBOUND(w$); w$(1)
s[1] = "changed"
PRINT w$(1)
' Back again: a string array into a string list.
w$(0) = "first"
s.FromArray w$()
PRINT s.Count; s[0]; s[1]

' A _FLOAT item keeps its value both ways.
REDIM g(2) AS _FLOAT
g(0) = 1.5: g(1) = -2.25: g(2) = 1E+300
f.FromArray g()
REDIM g(0) AS _FLOAT
f.ToArray g()
PRINT UBOUND(g); g(0); g(1); g(2)

' An empty list erases the array.
REDIM e(1 TO 4) AS LONG
l.Clear
l.ToArray e()
PRINT "after the empty list:";
PRINT UBOUND(e)
PRINT

' An array not allocated: error 9, and the list is unchanged.
l.Add 1
l.Add 2
l.FromArray e()
PRINT "count"; l.Count

' A parameter array, in a SUB.
REDIM p(7) AS LONG
fill p()
PRINT LBOUND(p); UBOUND(p); p(0); p(1)

' Records, with a string member, each way (task 4.1): the array and the list hold copies of their own.
TYPE Person
    nm AS STRING
    age AS LONG
END TYPE
DIM people AS LIST OF Person
DIM one AS Person
one.nm = "Ann": one.age = 1
people.Add one
one.nm = "Bob": one.age = 2
people.Add one
REDIM r(0) AS Person
people.ToArray r()
PRINT LBOUND(r); UBOUND(r); r(0).nm; r(1).nm; r(1).age
r(0).nm = "Zed"
PRINT people[0].nm
REDIM r2(1 TO 3) AS Person
r2(3).nm = "Cy"
people.FromArray r2()
PRINT people.Count; people[2].nm; "|"; people[0].nm; "|"
r2(3).nm = "Dee"
PRINT people[2].nm
SYSTEM

handler:
PRINT " error"; ERR; "at"; _ERRORLINE
RESUME NEXT

SUB fill (x() AS LONG)
    DIM t AS LIST OF LONG
    t.Add 10
    t.Add 20
    t.ToArray x()
END SUB
