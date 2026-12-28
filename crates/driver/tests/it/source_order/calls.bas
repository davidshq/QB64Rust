' The order of the calls in each statement: F prints its argument, so every line must count up from 1.
$CONSOLE:ONLY
$UNSTABLE:TYPEFIELDS
TYPE Plain
    n AS LONG
    v(0 TO 9) AS LONG
    f AS STRING * 4
END TYPE
TYPE Named
    n AS LONG
    s AS STRING
    f AS STRING * 2
    b AS _BYTE
END TYPE
TYPE Owner
    s AS STRING
    _DYNAMIC v(0 TO 9) AS LONG
END TYPE
TYPE Outer
    r(0 TO 9) AS Named
    l AS LIST OF LONG
END TYPE
REF TYPE City
    n AS LONG
    s AS STRING
END TYPE

DIM a(0 TO 9) AS LONG, sa(0 TO 9) AS STRING, fx(0 TO 9) AS STRING * 4, bits(0 TO 9) AS _BIT * 4, d2(0 TO 9, 0 TO 9) AS LONG
DIM SHARED p(0 TO 9) AS Plain, q(0 TO 9) AS Named, o(0 TO 9) AS Owner, u(0 TO 9) AS Outer
DIM r AS Named, x AS LONG, y AS LONG, t AS STRING, i AS LONG
DIM li(0 TO 9) AS LIST OF LONG, ms(0 TO 9) AS MAP OF LONG TO LONG, ml AS MAP OF LONG TO LIST OF LONG, l AS LIST OF LONG
DIM cs AS LIST OF City, lq AS LIST OF Named
FOR i = 0 TO 9
    cs.ADD(NEW City(n = i))
    lq.ADD(q(i))
    l.ADD(i)
NEXT

PRINT "assign";: a(F(1)) = F(2): PRINT a(1)
PRINT "string";: sa(F(1)) = S(2): PRINT sa(1)
PRINT "fixed";: fx(F(1)) = S(2): PRINT fx(1)
PRINT "bit";: bits(F(1)) = F(2): PRINT bits(1)
PRINT "two dimensions";: d2(F(1), F(2)) = F(3): PRINT d2(1, 2)
PRINT "member";: q(F(1)).n = F(2): PRINT q(1).n
PRINT "member string";: q(F(1)).s = S(2): PRINT q(1).s
PRINT "member fixed";: q(F(1)).f = S(2): PRINT q(1).f
PRINT "member byte";: q(F(1)).b = F(2): PRINT q(1).b
PRINT "member array";: p(F(1)).v(F(2)) = F(3): PRINT p(1).v(2)
PRINT "dynamic member";: o(F(1)).v(F(2)) = F(3): PRINT o(1).v(2)
PRINT "deep";: u(F(1)).r(F(2)).s = S(3): PRINT u(1).r(2).s
PRINT "deep number";: u(F(1)).r(F(2)).n = F(3): PRINT u(1).r(2).n
PRINT "record";: q(F(1)) = q(F(2)): PRINT
PRINT "plain record";: p(F(1)) = p(F(2)): PRINT
PRINT "owner";: o(F(1)) = o(F(2)): PRINT
PRINT "result";: q(F(1)) = Make(2): PRINT q(1).n; q(1).s
PRINT "deep result";: u(F(1)).r(F(2)) = Make(3): PRINT u(1).r(2).n
PRINT "list item";: l[F(1)] = F(2): PRINT l[1]
PRINT "list record";: lq[F(1)].n = F(2): PRINT lq[1].n
PRINT "list whole record";: lq[F(1)] = q(F(2)): PRINT lq[1].n
PRINT "list result";: lq[F(1)] = Make(2): PRINT lq[1].n
PRINT "map item";: ms(F(1))[F(2)] = F(3): PRINT ms(1)[2]
PRINT "map of lists";: ml[F(1)] = li(F(2)): PRINT ml.COUNT
PRINT "map of lists, literal";: ml[F(1)] = [F(2), F(3)]: PRINT ml[1][1]
PRINT "list";: li(F(1)) = [F(2), F(3)]: PRINT li(1)[1]
PRINT "member list";: u(F(1)).l = [F(2)]: PRINT u(1).l[0]
PRINT "shared";: cs[F(1)].n = F(2): PRINT cs[1].n
PRINT "compound";: a(F(1)) += F(2): PRINT a(1)
PRINT "compound member";: q(F(1)).n += F(2): PRINT
PRINT "several";: a(F(1)), q(F(2)).s, x = Three(3): PRINT a(1); q(2).s; x
PRINT "several plain";: x, t, y = Three(1): PRINT x; t; y
i = 1: i, t, a(i) = Three(1): PRINT "index a target"; i; a(1)
PRINT "swap";: SWAP a(F(1)), a(F(2)): PRINT
PRINT "swap records";: SWAP q(F(1)), q(F(2)): PRINT
PRINT "swap owners";: SWAP o(F(1)), o(F(2)): PRINT
PRINT "add";: li(F(1)).ADD(F(2)): PRINT li(1).COUNT
PRINT "insert";: li(F(1)).INSERT(F(2), F(3)): PRINT
PRINT "has";: PRINT li(F(1)).HAS(F(2)); ms(F(1)).HAS(F(2))
PRINT "mid";: sa(3) = "abcdef": MID$(sa(F(3)), F(4), F(5)) = S(6): PRINT sa(3)
PRINT "lset";: LSET fx(F(1)) = S(2): PRINT fx(1)
PRINT "asc";: sa(1) = "abc": ASC(sa(F(1)), F(2)) = 64 + F(3): PRINT sa(1)
OPEN "calls.tmp" FOR RANDOM AS #1 LEN = 8
PRINT "field";: FIELD #F(1), F(4) AS sa(F(5)), F(2) AS sa(F(6)): PRINT LEN(sa(5)); LEN(sa(6))
PRINT "put";: PUT #F(1), F(2), a(F(3)): PRINT
PRINT "get";: GET #F(1), F(2), a(F(3)): PRINT
CLOSE
KILL "calls.tmp"
DIM m(0 TO 3) AS _MEM, b(0 TO 9) AS LONG
m(1) = _MEM(b(0))
PRINT "memput";: _MEMPUT m(F(1)), m(1).OFFSET + F(4), F(5) AS LONG: PRINT b(1)
PRINT "memput variable";: _MEMPUT m(F(1)), m(1).OFFSET + F(4), a(F(5)): PRINT
PRINT "memput string";: _MEMPUT m(F(1)), m(1).OFFSET + F(4), S(5): PRINT
PRINT "memget";: _MEMGET m(F(1)), m(1).OFFSET + F(4), a(F(5)): PRINT
PRINT "memfill";: _MEMFILL m(F(1)), m(1).OFFSET + F(4), F(5) + 3, S(6): PRINT
PRINT "memfill as";: _MEMFILL m(F(1)), m(1).OFFSET + F(4), F(8), F(9) AS LONG: PRINT b(2)
$CHECKING:OFF
PRINT "unchecked";: q(F(1)).n = F(2): PRINT q(1).n
PRINT "unchecked element";: a(F(1)) = F(2): PRINT a(1)
PRINT "unchecked result";: q(F(1)) = Make(2): PRINT q(1).n
PRINT "unchecked memget";: _MEMGET m(1), m(1).OFFSET + F(4), a(F(5)): PRINT
PRINT "unchecked memput";: _MEMPUT m(1), m(1).OFFSET + F(4), a(F(5)): PRINT
$CHECKING:ON
PRINT "redim member";: REDIM o(F(1)).v(F(2) TO F(3)) AS LONG: PRINT LBOUND(o(1).v); UBOUND(o(1).v)
PRINT "whole member arrays";: p(F(1)).v() = p(F(2)).v(): PRINT
PRINT "copy range";: _ARRAYCOPY p(F(1)).v(F(2) TO F(3)) TO p(F(4)).v(F(5)): PRINT
DIM e2(0 TO 9, 0 TO 9) AS LONG
PRINT "copy two";: _ARRAYCOPY d2(F(1) TO F(2), F(3) TO F(4)) TO e2(F(5), F(6)): PRINT e2(5, 6)
PRINT "call";: Four(F(1), a(F(2)), q(F(3)), S(4))
PRINT "call BYREF";: Two(BYREF a(F(1)), BYREF q(F(2)))
PRINT "minus";: PRINT F(1) - F(2) - F(3) * F(4)
PRINT "join";: PRINT S(1) + S(2) + S(3)
PRINT "compare";: PRINT F(1) = F(2); S(3) < S(4)
PRINT "element";: PRINT d2(F(1), F(2)) + p(F(3)).v(F(4))
PRINT "field of new";: PRINT cs[F(1)].n + cs[F(2)].n
PRINT "literal";: l = [F(1), F(2), F(3)]: PRINT l.COUNT
PRINT "new";: cs.ADD(NEW City(s = S(1), n = F(2))): PRINT
SYSTEM

FUNCTION F (n AS LONG) RETURNS LONG
    PRINT n;
    RETURN n
END FUNCTION

FUNCTION S (n AS LONG) RETURNS STRING
    PRINT n;
    RETURN CHR$(64 + n) + "+"
END FUNCTION

FUNCTION Make (n AS LONG) RETURNS Named
    DIM r AS Named
    PRINT n;
    r.n = n: r.s = "made"
    RETURN r
END FUNCTION

FUNCTION Three (n AS LONG) RETURNS (a AS LONG, b AS STRING, c AS LONG)
    PRINT n;
    RETURN 7, "eight", 9
END FUNCTION

SUB Four (a AS LONG, b AS LONG, c AS Named, d AS STRING)
    PRINT "|"; a; b; c.n; d
END SUB

SUB Two (BYREF a AS LONG, BYREF b AS Named)
    PRINT "|"; a; b.n
END SUB
