$EXTENSIONS:QB64RUST, !TRYCATCH
$CONSOLE:ONLY
' The first half of v105_a1 with TRYCATCH off: the empty value of the part that failed is stored, as in QB64pe.
TYPE Rec
    n AS LONG
    s AS STRING
    f AS STRING * 4
END TYPE
REF TYPE Node
    v AS LONG
    s AS STRING
    l AS LIST OF LONG
END TYPE
DIM x AS LONG, d AS DOUBLE, b AS _UNSIGNED _BIT * 3, s AS STRING, f AS STRING * 4, r AS Rec, bad AS LONG
DIM a(3) AS LONG, sa(3) AS STRING, fa(3) AS STRING * 4, ra(3) AS Rec, src(3) AS Rec
DIM l AS LIST OF LONG, ls AS LIST OF STRING, la(2) AS LIST OF LONG, m AS MAP OF STRING TO LONG
DIM n AS Node = NEW Node, n2 AS Node OR NOTHING
ON ERROR GOTO handler
bad = 99
x = 7: x = ASC(""): PRINT "x"; x
d = 7.5: d = ASC("") / 2: PRINT "d"; d
b = 5: b = ASC(""): PRINT "b"; b
s = "old": s = CHR$(-1): PRINT "s "; s
f = "old": f = CHR$(-1): PRINT "f "; f
r.n = 5: r.n = ASC(""): PRINT "r.n"; r.n
r.s = "old": r.s = CHR$(-1): PRINT "r.s "; r.s
r.f = "old": r.f = CHR$(-1): PRINT "r.f "; r.f
a(1) = 8: a(1) = ASC(""): PRINT "a(1)"; a(1)
sa(1) = "old": sa(1) = CHR$(-1): PRINT "sa(1) "; sa(1)
fa(1) = "old": fa(1) = CHR$(-1): PRINT "fa(1) "; fa(1)
ra(1).n = 9: ra(1).n = ASC(""): PRINT "ra(1).n"; ra(1).n
ra(1).s = "old": ra(1).s = CHR$(-1): PRINT "ra(1).s "; ra(1).s
ra(1).f = "old": ra(1).f = CHR$(-1): PRINT "ra(1).f "; ra(1).f
r.n = 5: r.s = "old": r = MakeRec(ASC("")): PRINT "r"; r.n; r.s
ra(1).n = 5: ra(1).s = "old": ra(1) = MakeRec(ASC("")): PRINT "ra(1)"; ra(1).n; ra(1).s
src(0).n = 1: src(0).s = "zero"
r.n = 5: r.s = "old": r = src(bad): PRINT "r"; r.n; r.s
ra(0).n = 77: ra(bad) = r: PRINT "ra(0)"; ra(0).n
l = [1, 2, 3]: l = MakeList(ASC("")): PRINT "l"; l.Count
la(1) = [1, 2]: la(1) = MakeList(ASC("")): PRINT "la(1)"; la(1).Count
la(1) = [1, 2]: la(1) = la(bad): PRINT "la(1)"; la(1).Count
l = [1, 2, 3]: l[1] = ASC(""): PRINT "l[1]"; l[1]
ls = ["old"]: ls[0] = CHR$(-1): PRINT "ls[0] "; ls[0]
m["k"] = 6: m["k"] = ASC(""): m["new"] = ASC(""): PRINT "m"; m["k"]; m.Count
n.v = 3: n.v = ASC(""): PRINT "n.v"; n.v
n.s = "old": n.s = CHR$(-1): PRINT "n.s "; n.s
n.l = [1, 2]: n.l = MakeList(ASC("")): PRINT "n.l"; n.l.Count
n2 = n: n2 = MakeNode(ASC("")): IF n2 = n THEN PRINT "n2 kept" ELSE PRINT "n2 changed"
x = 7: x += ASC(""): PRINT "x"; x
a(0) = 5: a(bad) += 1: PRINT "a(0)"; a(0)
s = "one": s = "two": x = 1: x = LEN("abc"): PRINT s; x
SYSTEM

handler:
PRINT "["; _TOSTR$(ERR); "] ";
RESUME NEXT

FUNCTION MakeRec (k AS LONG) RETURNS Rec
    MakeRec.n = 1
    MakeRec.s = "new"
    IF k < 0 THEN ERROR 101
END FUNCTION

FUNCTION MakeList (k AS LONG) RETURNS LIST OF LONG
    MakeList.Add(1)
    IF k < 0 THEN ERROR 102
END FUNCTION

FUNCTION MakeNode (k AS LONG) RETURNS Node
    MakeNode = NEW Node
    IF k < 0 THEN ERROR 103
END FUNCTION
