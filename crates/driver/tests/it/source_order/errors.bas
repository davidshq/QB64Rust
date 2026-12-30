' Errors in the target or the value, and values that make the target's array smaller, each in a TRY part.
' A target that is not there raises error 9 before the value is evaluated. A value that shrinks its target's array
' raises error 9 too, and nothing is stored.
$CONSOLE:ONLY
$UNSTABLE:TYPEFIELDS
TYPE Named
    n AS LONG
    s AS STRING
    f AS STRING * 2
END TYPE
TYPE Plain
    n AS LONG
    v(0 TO 3) AS LONG
END TYPE
TYPE Owner
    _DYNAMIC v(0 TO 3) AS LONG
END TYPE
DIM SHARED r() AS Named, p() AS Plain, a() AS LONG, st() AS STRING, bi() AS _BIT * 4, o() AS Owner: REDIM r(0 TO 5), p(0 TO 5), a(0 TO 5), st(0 TO 5), bi(0 TO 5), o(0 TO 5)
DIM SHARED l AS LIST OF LONG, lr AS LIST OF Named, m AS MAP OF STRING TO LONG, g AS Named
DIM x AS LONG, k AS LONG
DIM li(0 TO 2) AS LIST OF LONG
FOR k = 1 TO 30
    REDIM r(0 TO 5) AS Named, p(0 TO 5) AS Plain, a(0 TO 5) AS LONG, st(0 TO 5) AS STRING, bi(0 TO 5) AS _BIT * 4, o(0 TO 5) AS Owner
    l = [1, 2, 3]: lr.CLEAR(): lr.ADD(g): lr.ADD(g)
    PRINT k;
    TRY
        SELECT CASE k
            CASE 1: r(9).n = F(2)
            CASE 2: r(9).s = S(2)
            CASE 3: r(9).f = S(2)
            CASE 4: r(9) = Make(2)
            CASE 5: r(9) = r(F(2))
            CASE 6: a(9) = F(2)
            CASE 7: st(9) = S(2)
            CASE 8: bi(9) = F(2)
            CASE 9: p(1).v(9) = F(2)
            CASE 10: o(1).v(9) = F(2)
            CASE 11: l[9] = F(2)
            CASE 12: lr[9].n = F(2)
            CASE 13: lr[9] = Make(2)
            CASE 14: r(9).n = ASC("")
            CASE 15: r(5).n = Shrink
            CASE 16: r(5).s = STR$(Shrink)
            CASE 17: r(5).f = STR$(Shrink)
            CASE 18: r(5) = Make(Shrink)
            CASE 19: a(5) = Shrink
            CASE 20: st(5) = STR$(Shrink)
            CASE 21: bi(5) = Shrink
            CASE 22: p(5).v(3) = Shrink
            CASE 23: o(5).v(3) = Shrink
            CASE 24: l[2] = Shrink
            CASE 25: lr[1].n = Shrink
            CASE 26: lr[1] = Make(Shrink)
            CASE 27: a(9), x = Two(1)
            CASE 28: li(9).ADD(F(2))
            CASE 29: SWAP r(9), r(F(1))
            CASE 30: ShowAll(r(1), a(), l, m, st(1), g, ASC(""))
        END SELECT
        PRINT "stored";
    CATCH
        PRINT "error"; ERR;
    END TRY
    PRINT
NEXT
SYSTEM

FUNCTION F (n AS LONG) RETURNS LONG
    PRINT n;
    RETURN n
END FUNCTION

FUNCTION S (n AS LONG) RETURNS STRING
    PRINT n;
    RETURN "s"
END FUNCTION

FUNCTION Make (n AS LONG) RETURNS Named
    DIM r AS Named
    PRINT "make"; n;
    r.n = n: r.s = "made"
    RETURN r
END FUNCTION

FUNCTION Two (n AS LONG) RETURNS (a AS LONG, b AS LONG)
    PRINT "two";
    RETURN n, n
END FUNCTION

FUNCTION Shrink () RETURNS LONG
    PRINT "shrink";
    REDIM r(0 TO 2) AS Named, p(0 TO 2) AS Plain, a(0 TO 2) AS LONG, st(0 TO 2) AS STRING, bi(0 TO 2) AS _BIT * 4, o(0 TO 2) AS Owner
    l.CLEAR()
    lr.CLEAR()
    RETURN 1
END FUNCTION

SUB ShowAll (r AS Named, a() AS LONG, l AS LIST OF LONG, m AS MAP OF STRING TO LONG, u AS STRING, g AS Named, x AS LONG)
    PRINT "shown";
END SUB
