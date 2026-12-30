' As values.bas, where a statement nests, repeats or evaluates a part only when needed. Fresh sets every variable to
' "old" or a small number, and each function below changes them.
$CONSOLE:ONLY
TYPE Named
    n AS LONG
    s AS STRING
END TYPE
REF TYPE City
    n AS LONG
    s AS STRING
    r AS Named
END TYPE
DIM SHARED t AS STRING, n AS LONG, q AS Named, a(1 TO 3) AS LONG, w(1 TO 2) AS STRING, l AS LIST OF LONG
DIM SHARED ls AS LIST OF STRING, c AS City = NEW City(n = 1), m AS MAP OF STRING TO LONG, bi(0 TO 9) AS _BIT * 4
DIM SHARED cs AS LIST OF City, lq AS LIST OF Named, f AS STRING * 3
DIM i AS LONG, d AS City = NEW City(n = 0)
Fresh(): ls = [t, Chg()]: PRINT "literal "; ls[0]
Fresh(): ls = [t + "", f, Chg()]: PRINT "literal "; ls[0]; ls[1]
Fresh(): d = NEW City(s = t, n = ChgN()): PRINT "new "; d.s
Fresh(): d = NEW City(r = q, n = ChgN()): PRINT "new record "; d.r.s
Fresh(): t += Chg(): PRINT "add "; t
Fresh(): n += ChgN(): PRINT "add"; n
Fresh(): PRINT "text "; $"{t}{Chg()}"; " "; $"{n}{Chg()}"
Fresh(): PRINT "using "; : PRINT USING "& &"; t; Chg()
Fresh(): PRINT "iif "; _IIF(ChgN() = 0, t, "x")
Fresh(): PRINT "nested "; Id(t + Chg()) + Id(t)
Fresh(): PRINT "nested two "; Both(t, Id(Chg())); Both(t, Both(t, Chg()))
Fresh(): PRINT "chars "; LTRIM$(t) + MID$(t, 1) + Chg()
Fresh(): PRINT "compare"; t = "old" _ANDALSO Chg() = ""; LEFT$(t, 3) = "old" + Chg()
FOR i = 1 TO 3
    Fresh()
    IF n = 0 _ANDALSO Count(q, a(), l, t, ChgN()) > 0 THEN PRINT "wrong"
    IF n = 1 _ORELSE Count(q, a(), l, t, ChgN()) > 0 THEN PRINT "right";
    PRINT _IIF(n = 1, 5, Count(q, a(), l, t, ChgN())); _IIF(n = 1, Count(q, a(), l, t, ChgN()), 5)
NEXT
Fresh(): PRINT "right side"; n = 1 _ANDALSO Count(q, a(), l, t, ChgN()) = 303
Fresh(): PRINT "right side"; n = 0 _ORELSE Count(q, a(), l, t, ChgN()) = 303
i = 0
Fresh()
DO WHILE Count(q, a(), l, t, ChgN()) < 1000
    i = i + 1: IF i > 3 THEN EXIT DO
LOOP
PRINT "loops"; i
Fresh(): bi(1) = 3: bi(9) = -2: Bits(bi(), ChgB())
Fresh(): Elem(a(1), w(1), ChgN())
Fresh(): PRINT "function "; Outer(3)
cs.ADD(NEW City(n = 5)): cs.ADD(NEW City(n = 6))
i = 0
cs[i].n, i = Two(): PRINT "field targets"; cs[0].n; cs[1].n; i
Fresh(): lq.CLEAR(): lq.ADD(q): lq[0].s, m[t] = Pair(): PRINT "keys "; lq[0].s; m.HAS("old"); m.HAS("new")
DIM b AS _BIT * 5, o AS _OFFSET, u AS _UNSIGNED _INTEGER64
b = 3: o = 3: u = 18446744073709551615~&&
SELECT CASE b: CASE 2.6: PRINT "wrong": CASE 3: PRINT "bit": END SELECT
SELECT CASE b: CASE Zero(): PRINT "wrong": CASE 2.5 TO 3.5: PRINT "bit": END SELECT
SELECT CASE o: CASE 4: PRINT "wrong": CASE 3: PRINT "offset": END SELECT
SELECT CASE u: CASE -1: PRINT "u-1"; (u = -1): CASE ELSE: PRINT "uelse"; (u = -1): END SELECT
SYSTEM

SUB Fresh
    DIM i AS LONG
    t = "old": n = 1: q.s = "old": q.n = 1: f = "old"
    FOR i = 1 TO 3: a(i) = i: NEXT
    w(1) = "old": l = [1, 2]: m.CLEAR()
END SUB
SUB Change
    t = "new": n = 70: q.s = "new": q.n = 70: a(1) = 70: w(1) = "new": l = [70]: f = "new"
END SUB
FUNCTION Chg RETURNS STRING
    Change()
    RETURN ""
END FUNCTION
FUNCTION ChgN RETURNS LONG
    Change()
    RETURN 0
END FUNCTION
FUNCTION ChgB RETURNS LONG
    bi(1) = 1: bi(9) = 1
    RETURN 0
END FUNCTION
FUNCTION Zero RETURNS LONG
    RETURN 0
END FUNCTION
FUNCTION Id (s AS STRING) RETURNS STRING
    RETURN s
END FUNCTION
FUNCTION Both (s AS STRING, u AS STRING) RETURNS STRING
    RETURN "<" + s + "," + u + ">"
END FUNCTION
FUNCTION Two RETURNS (a AS LONG, b AS LONG)
    RETURN 8, 1
END FUNCTION
FUNCTION Pair RETURNS (a AS STRING, b AS LONG)
    Change()
    RETURN "pair", 1
END FUNCTION
FUNCTION Count (r AS Named, b() AS LONG, d AS LIST OF LONG, e AS STRING, z AS LONG) RETURNS LONG
    RETURN r.n + b(1) + d[0] + LEN(e) * 100
END FUNCTION
SUB Bits (b() AS _BIT * 4, z AS LONG)
    PRINT "bits"; b(1); b(9)
END SUB
SUB Elem (x AS LONG, s AS STRING, z AS LONG)
    PRINT "elements"; x; s
END SUB
FUNCTION Outer (k AS LONG) RETURNS STRING
    DIM s AS STRING, r AS Named
    s = "k" + LTRIM$(STR$(k)): r.s = s
    IF k = 0 THEN RETURN "."
    RETURN Tell(s, r, Outer(k - 1)) + s
END FUNCTION
FUNCTION Tell (s AS STRING, r AS Named, z AS STRING) RETURNS STRING
    RETURN s + r.s + z
END FUNCTION
