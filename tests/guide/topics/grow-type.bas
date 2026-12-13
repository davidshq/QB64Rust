$CONSOLE:ONLY
' The same gems kept three ways: three arrays side by side, one array of a TYPE, and a list of the TYPE.
TYPE Gem
    row AS INTEGER
    col AS INTEGER
    value AS INTEGER
END TYPE

DIM gemRow(1 TO 3) AS INTEGER
DIM gemCol(1 TO 3) AS INTEGER
DIM gemValue(1 TO 3) AS INTEGER
DIM gems(1 TO 3) AS Gem
DIM found AS LIST OF Gem
DIM g AS Gem
DIM i AS INTEGER

' Three arrays: gem i is gemRow(i), gemCol(i) and gemValue(i), and only the same i ties them together.
gemRow(1) = 4: gemCol(1) = 4: gemValue(1) = 10
gemRow(2) = 6: gemCol(2) = 12: gemValue(2) = 20
gemRow(3) = 8: gemCol(3) = 2: gemValue(3) = 10
PRINT "Three arrays:"
FOR i = 1 TO 3
    PRINT "  gem " + _TOSTR$(i) + " at row " + _TOSTR$(gemRow(i)) + ", column " + _TOSTR$(gemCol(i)) + _
        ", worth " + _TOSTR$(gemValue(i))
NEXT

' One array of a TYPE: gem i is gems(i), one value with three members.
FOR i = 1 TO 3
    gems(i).row = gemRow(i)
    gems(i).col = gemCol(i)
    gems(i).value = gemValue(i)
NEXT
PRINT "One array of Gem:"
FOR i = 1 TO 3
    ShowGem(gems(i))
NEXT

' A list of the TYPE has no size to choose: a gem is added when it is found, and taken out when it is spent.
g.row = 6: g.col = 12: g.value = 20
found.Add(g)
found.Add(gems(1))
PRINT "Found"; found.Count; "gems:"
FOR i = 0 TO found.Count - 1
    ShowGem(found[i])
NEXT
found.Remove(0)
PRINT "After one is spent,"; found.Count; "is left:"
ShowGem(found[0])
SYSTEM

' Prints one gem: a whole record passes as one parameter.
SUB ShowGem (one AS Gem)
    PRINT "  at row " + _TOSTR$(one.row) + ", column " + _TOSTR$(one.col) + ", worth " + _TOSTR$(one.value)
END SUB
