$CONSOLE:ONLY
' Verification (2026-12-15): BYREF before a parameter and its argument shares the caller's variable, the language
' extension PARAMS (OpenSpec change parameter-passing). QB64pe rejects the $EXTENSIONS line, so this program is
' judged by its diverged output. Its twin v97_b2_byref_twin writes no BYREF, where a plain variable is shared, and
' passes the copied arguments through variables of their own; QB64pe records it, and the two print the same.
$EXTENSIONS:PARAMS
TYPE Rec
    n AS LONG
    s AS STRING
    a(1 TO 3) AS INTEGER
END TYPE
DIM b AS _BYTE, ub AS _UNSIGNED _BYTE, i AS INTEGER, ui AS _UNSIGNED INTEGER
DIM l AS LONG, ul AS _UNSIGNED LONG, q AS _INTEGER64, uq AS _UNSIGNED _INTEGER64
DIM s AS SINGLE, d AS DOUBLE, f AS _FLOAT, o AS _OFFSET
b = 1: ub = 2: i = 3: ui = 4: l = 5: ul = 6: q = 7: uq = 8
s = 1.5: d = 2.5: f = 3.5: o = 9
' Each numeric type, shared: the caller sees the change.
Nums BYREF b, BYREF ub, BYREF i, BYREF ui, BYREF l, BYREF ul, BYREF q, BYREF uq
PRINT b; ub; i; ui; l; ul; q; uq
Reals BYREF s, BYREF d, BYREF f, BYREF o
PRINT s; d; f; o
' A string, a fixed-length string, an element of each, a record, a record's member and an element's member.
DIM t AS STRING, fx AS STRING * 5, names(1 TO 2) AS STRING, r AS Rec, rs(1 TO 2) AS Rec, v(1 TO 3) AS LONG
t = "abc": fx = "fixed": names(2) = "bob"
Shout BYREF t: Shout BYREF names(2)
PRINT t; "|"; names(2)
Five BYREF fx
PRINT fx
r.n = 1: r.s = "rec": r.a(2) = 2
Change BYREF r: Change BYREF rs(2)
PRINT r.n; r.s; r.a(2); rs(2).n; rs(2).s
v(3) = 30
Bump BYREF v(3): Bump BYREF r.n: Bump BYREF rs(2).n
PRINT v(3); r.n; rs(2).n
' A member array's element is shared too.
Small BYREF r.a(2)
PRINT r.a(2)
' A whole array.
Fill BYREF v()
PRINT v(1); v(2); v(3)
' A FUNCTION's BYREF parameter, in an expression and as a statement's argument.
n& = 10
PRINT Twice&(BYREF n&); n&
PRINT Twice&(BYREF n&) + Twice&(BYREF n&); n&
' Copies and BYREF in one call: only the marked arguments change.
x& = 1: y& = 2: w$ = "w"
Both x&, BYREF y&, w$
PRINT x&; y&; w$
' SWAP of two BYREF parameters swaps the caller's variables.
x& = 1: y& = 2
Swapper BYREF x&, BYREF y&
PRINT x&; y&
' A BYREF parameter passed on to another BYREF parameter, and one that calls itself.
k& = 0
Outer BYREF k&
PRINT k&
k& = 0
Count BYREF k&, 4
PRINT k&
' The same variable twice: as a copy and shared.
z& = 5
Both z&, BYREF z&, w$
PRINT z&
SYSTEM

SUB Nums (BYREF b AS _BYTE, BYREF ub AS _UNSIGNED _BYTE, BYREF i AS INTEGER, BYREF ui AS _UNSIGNED INTEGER, BYREF l AS LONG, BYREF ul AS _UNSIGNED LONG, BYREF q AS _INTEGER64, BYREF uq AS _UNSIGNED _INTEGER64)
    b = b + 100: ub = ub + 100: i = i + 100: ui = ui + 100
    l = l + 100: ul = ul + 100: q = q + 100: uq = uq + 100
END SUB

SUB Reals (BYREF s AS SINGLE, BYREF d AS DOUBLE, BYREF f AS _FLOAT, BYREF o AS _OFFSET)
    s = s * 2: d = d * 2: f = f * 2: o = o + 1
END SUB

SUB Shout (BYREF s AS STRING)
    s = UCASE$(s) + "!"
END SUB

SUB Five (BYREF s AS STRING * 5)
    s = "12345678"
END SUB

SUB Change (BYREF x AS Rec)
    x.n = x.n + 50: x.s = x.s + "+": x.a(2) = x.a(2) + 1
END SUB

SUB Bump (BYREF x AS LONG)
    x = x + 1
END SUB

SUB Small (BYREF x AS INTEGER)
    x = -x
END SUB

SUB Fill (BYREF a() AS LONG)
    FOR j = LBOUND(a) TO UBOUND(a)
        a(j) = a(j) + j
    NEXT
END SUB

FUNCTION Twice& (BYREF n AS LONG)
    n = n * 2
    Twice& = n
END FUNCTION

SUB Both (a AS LONG, BYREF c AS LONG, s AS STRING)
    a = a + 10: c = c + 10: s = s + "!"
    PRINT a; c; s
END SUB

SUB Swapper (BYREF a AS LONG, BYREF c AS LONG)
    SWAP a, c
END SUB

SUB Outer (BYREF n AS LONG)
    n = n + 1
    Bump BYREF n
END SUB

SUB Count (BYREF total AS LONG, depth AS LONG)
    IF depth = 0 THEN EXIT SUB
    total = total + depth
    Count BYREF total, depth - 1
END SUB
