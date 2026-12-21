$EXTENSIONS:RETURNVALUE, CALLPARENS, COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-21): an element, a member of an element and an item as the first target of a statement
' that takes several results (Q22 of the language specification; spec language/procedures, "Taking several
' results"). It is read so where CALLPARENS is on too, since `a (1), x = 5` is a call of the old form without it.
' QB64pe rejects the $EXTENSIONS line; this program is judged by its output in tests\verification\diverged\. No
' twin, as v96_c1.
TYPE Pt
    x AS LONG
    y AS LONG
END TYPE
DIM a(3) AS LONG, r AS LONG, k AS LONG, pts(2) AS Pt
DIM names AS LIST OF STRING, ages AS MAP OF STRING TO LONG
a(1), r = DivMod(17, 5)
PRINT a(1); r
' Each index is evaluated after the call, from left to right.
k = 2
a(k), a(k + 1) = DivMod(9, 4)
PRINT a(2); a(3)
pts(1).x, pts(1).y = DivMod(7, 2)
PRINT pts(1).x; pts(1).y
names.Add("")
names[0], r = Named(4)
PRINT names[0]; r
ages["bo"], r = DivMod(30, 7)
PRINT ages["bo"]; r
' Error 9 in the first target's index: that target is not stored, and RESUME NEXT goes on with the next one.
ON ERROR GOTO Handler
r = 9: k = 7
10 a(k), r = DivMod(17, 5)
PRINT "after 10:"; r
SYSTEM

Handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
    RETURN a \ b, a MOD b
END FUNCTION

FUNCTION Named (n AS LONG) RETURNS (text AS STRING, twice AS LONG)
    RETURN "n" + _TOSTR$(n), n * 2
END FUNCTION
