' TEST: typed
' Spec language/compound-assignment: the read and the store of the target share one place. A constant index
' and a plain name are used as they are; any other index, a plain variable too, is stored first in a hidden
' variable, in a procedure one of its own (design 4 of compound-assign).
$EXTENSIONS:OPASSIGN
DIM a(5) AS INTEGER
n& = 1
n& += 2
a(2) -= n&
a(i%) *= 3
s$ += "x"

SUB Grow (b() AS INTEGER, j AS INTEGER)
    b(j + 1) += j
END SUB
