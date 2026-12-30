' Each kind of part in each place it can stand in, before a FUNCTION that changes every variable: each line must show
' the value the part had when its turn came. Such a value is "old" or a number from 1 to 9; a changed one is "new" or
' starts with 70.
$CONSOLE:ONLY
$UNSTABLE:TYPEFIELDS
TYPE Plain
    n AS LONG
    v(0 TO 3) AS LONG
END TYPE
TYPE Named
    n AS LONG
    s AS STRING
    f AS STRING * 3
END TYPE
TYPE Owner
    s AS STRING
    _DYNAMIC v(0 TO 1) AS LONG
END TYPE
REF TYPE City
    n AS LONG
    s AS STRING
    r AS Named
END TYPE

DIM SHARED t AS STRING, f AS STRING * 3, n AS LONG
DIM SHARED p AS Plain, q AS Named, o AS Owner
DIM SHARED nums(1 TO 2) AS LONG, words(1 TO 2) AS STRING, fixes(1 TO 2) AS STRING * 3, recs(1 TO 2) AS Named
DIM SHARED two(1 TO 2, 1 TO 3) AS INTEGER, owners(1 TO 2) AS Owner
DIM SHARED l AS LIST OF LONG, m AS MAP OF STRING TO LONG, ln AS LIST OF Named, ls AS LIST OF STRING
DIM SHARED c AS City = NEW City(n = 1, s = "old")
DIM SHARED dyn() AS LONG: REDIM dyn(1 TO 3)
DIM SHARED gone() AS LONG: REDIM gone(1 TO 3)
ERASE gone

' Strings: operators, comparisons, built-in functions, _IIF, a string passed on as it is.
PRINT "operators"
Fresh(): PRINT t + Chg()
Fresh(): PRINT f + Chg()
Fresh(): PRINT q.s + Chg(); q.f
Fresh(): PRINT words(1) + Chg()
Fresh(): PRINT fixes(2) + Chg()
Fresh(): PRINT recs(2).s + Chg()
Fresh(): PRINT ls[0] + Chg()
Fresh(): PRINT ln[0].s + Chg()
Fresh(): PRINT c.s + Chg()
Fresh(): PRINT c.r.s + Chg()
Fresh(): PRINT o.s + Chg()
Fresh(): PRINT t + t + Chg()
Fresh(): PRINT "" + t + Chg()
Fresh(): PRINT _IIF(n = 1, t, "x") + Chg()
Fresh(): PRINT _IIF(n = 1, f, "x") + Chg()
Fresh(): PRINT UCASE$(t) + Chg()
Fresh(): PRINT LEFT$(t, 3) + Chg()
Fresh(): PRINT RTRIM$(t) + Chg()
Fresh(): PRINT n + ChgN(); q.n * 1 + ChgN()
Fresh(): PRINT nums(1) - ChgN(); UBOUND(dyn) + ChgN()
Fresh(): PRINT l[0] + ChgN(); l.COUNT + ChgN()
Fresh(): PRINT m["a"] + ChgN(); c.n + ChgN()
PRINT "comparisons"
Fresh(): PRINT t = "old" + Chg(); (t = Old())
Fresh(): PRINT (f = Old())
Fresh(): PRINT (t < Old())
Fresh(): PRINT (n = 1 + ChgN())
PRINT "built-ins"
Fresh(): PRINT LEFT$(t, 3 + ChgN())
Fresh(): PRINT MID$(t, 1 + ChgN(), 2 + ChgN())
Fresh(): PRINT INSTR(t, "ld" + Chg())
Fresh(): PRINT INSTR(1 + ChgN(), t, "ld" + Chg())
Fresh(): PRINT _MAX(n, 0 + ChgN())
Fresh(): PRINT STRING$(n + 1, "ab" + Chg())
Fresh(): PRINT ASC(t, 1 + ChgN())

' Arguments of a procedure that takes copies.
PRINT "arguments"
Fresh(): ShowS(t, ChgN()): PRINT t
Fresh(): ShowS(f, ChgN())
Fresh(): ShowS(q.s, ChgN())
Fresh(): ShowS(words(1), ChgN())
Fresh(): ShowS(fixes(1), ChgN())
Fresh(): ShowS(ls[0], ChgN())
Fresh(): ShowS(c.s, ChgN())
Fresh(): ShowS((t), ChgN())
Fresh(): ShowS(t + "", ChgN())
Fresh(): ShowS(LEFT$(t, 3), ChgN())
Fresh(): ShowL(n, ChgN())
Fresh(): ShowP(p, ChgN()): PRINT p.n
Fresh(): ShowQ(q, ChgN()): PRINT q.s
Fresh(): ShowQ(recs(1), ChgN())
Fresh(): ShowQ(ln[0], ChgN())
Fresh(): ShowQ(c.r, ChgN())
Fresh(): ShowO(o, ChgN())
Fresh(): ShowO(owners(2), ChgN())
Fresh(): ShowList(l, ChgN()): PRINT l[0]
Fresh(): ShowMap(m, ChgN())
Fresh(): ShowCity(c, ChgN())
PRINT "arrays"
Fresh(): ShowNums(nums(), ChgN()): PRINT nums(1)
Fresh(): ShowNums(dyn(), ChgN()): PRINT UBOUND(dyn)
Fresh(): ShowNums(p.v(), ChgN())
Fresh(): ShowNums(o.v(), ChgN())
Fresh(): ShowNums(gone(), ChgN())
Fresh(): ShowWords(words(), ChgN())
Fresh(): ShowFixes(fixes(), ChgN())
Fresh(): ShowRecs(recs(), ChgN())
Fresh(): ShowOwners(owners(), ChgN())
Fresh(): ShowTwo(two(), ChgN())
PRINT "functions"
Fresh(): PRINT Count(q, nums(), l, t, ChgN()); Count(q, nums(), l, t, ChgN())
Fresh(): PRINT Count(q, nums(), l, t, Count(q, nums(), l, t, ChgN()))
PRINT "BYREF"
Fresh(): ByS(BYREF t, ChgN())
Fresh(): ByQ(BYREF q, ChgN())
Fresh(): ByNums(BYREF nums(), ChgN())

' The key of an item, and a value beside it.
PRINT "keys"
Fresh(): t = "a": PRINT m[t + LEFT$("", ChgN())]
Fresh(): t = "a": m[t] = 5 + ChgN(): PRINT m["a"]; m.HAS("new")
Fresh(): t = "a": m[t] += 5 + ChgN(): PRINT m["a"]; m.HAS("new")
SYSTEM

SUB Fresh
    DIM i AS LONG
    t = "old": f = "old": n = 1
    FOR i = 0 TO 3: p.v(i) = i + 1: NEXT
    p.n = 1
    q.n = 1: q.s = "old": q.f = "old"
    o.s = "old": REDIM o.v(0 TO 1) AS LONG: o.v(1) = 2
    REDIM dyn(1 TO 3) AS LONG: dyn(1) = 1: dyn(3) = 3
    FOR i = 1 TO 2
        nums(i) = i: words(i) = "old": fixes(i) = "old": recs(i) = q: owners(i) = o: two(i, 3) = i
    NEXT
    l = [1, 2]
    m.CLEAR(): m["a"] = 1
    ls = ["old"]
    ln.CLEAR(): ln.ADD(q)
    c = NEW City(n = 1, s = "old", r = q)
END SUB

SUB Change
    DIM i AS LONG
    t = "new": f = "new": n = 70
    p.n = 70: p.v(0) = 70: p.v(3) = 70
    q.n = 70: q.s = "new": q.f = "new"
    o.s = "new": REDIM o.v(0 TO 4) AS LONG
    REDIM dyn(1 TO 70) AS LONG
    FOR i = 1 TO 2
        nums(i) = 70: words(i) = "new": fixes(i) = "new": recs(i) = q: owners(i) = o: two(i, 3) = 70
    NEXT
    l.CLEAR(): l.ADD(70)
    m.CLEAR(): m["a"] = 70
    ls.CLEAR(): ls.ADD("new")
    ln.CLEAR(): ln.ADD(q)
    c.n = 70: c.s = "new": c.r = q
END SUB

FUNCTION Chg RETURNS STRING
    Change()
    RETURN ""
END FUNCTION

FUNCTION Old RETURNS STRING
    Change()
    RETURN "old"
END FUNCTION

FUNCTION ChgN RETURNS LONG
    Change()
    RETURN 0
END FUNCTION

SUB ShowS (a AS STRING, b AS LONG)
    PRINT "s "; a; b
END SUB

SUB ShowL (a AS LONG, b AS LONG)
    PRINT "n"; a; b
END SUB

SUB ShowP (a AS Plain, b AS LONG)
    PRINT "p"; a.n; a.v(0); a.v(3); b
END SUB

SUB ShowQ (a AS Named, b AS LONG)
    PRINT "q"; a.n; a.s; " "; a.f; b
END SUB

SUB ShowO (a AS Owner, b AS LONG)
    PRINT "o "; a.s; UBOUND(a.v); a.v(1); b
END SUB

SUB ShowList (a AS LIST OF LONG, b AS LONG)
    PRINT "l"; a.COUNT; a[0]; b
END SUB

SUB ShowMap (a AS MAP OF STRING TO LONG, b AS LONG)
    PRINT "m"; a.COUNT; a["a"]; b
END SUB

' A shared record is not copied: the parameter is the same record.
SUB ShowCity (a AS City, b AS LONG)
    PRINT "c"; a.n; a.s; b
END SUB

SUB ShowNums (a() AS LONG, b AS LONG)
    TRY
        PRINT "a"; LBOUND(a); UBOUND(a); a(LBOUND(a)); a(UBOUND(a)); b
    CATCH
        PRINT "error"; ERR
    END TRY
END SUB

SUB ShowWords (a() AS STRING, b AS LONG)
    PRINT "a "; a(1); a(2); b
END SUB

SUB ShowFixes (a() AS STRING * 3, b AS LONG)
    PRINT "a "; a(1); a(2); b
END SUB

SUB ShowRecs (a() AS Named, b AS LONG)
    PRINT "a"; a(1).n; a(2).s; " "; a(2).f; b
END SUB

SUB ShowOwners (a() AS Owner, b AS LONG)
    PRINT "a "; a(1).s; UBOUND(a(2).v); a(2).v(1); b
END SUB

SUB ShowTwo (a() AS INTEGER, b AS LONG)
    PRINT "a"; UBOUND(a, 1); UBOUND(a, 2); a(1, 3); a(2, 3); b
END SUB

FUNCTION Count (a AS Named, b() AS LONG, d AS LIST OF LONG, e AS STRING, z AS LONG) RETURNS LONG
    PRINT "[";a.s; b(1); d[0]; e; z; "]";
    RETURN a.n + b(2) + d[0] + LEN(e)
END FUNCTION

SUB ByS (BYREF a AS STRING, b AS LONG)
    PRINT "s "; a; b
END SUB

SUB ByQ (BYREF a AS Named, b AS LONG)
    PRINT "q"; a.n; a.s; b
END SUB

SUB ByNums (BYREF a() AS LONG, b AS LONG)
    PRINT "a"; a(1); b
END SUB
