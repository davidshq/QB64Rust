$CONSOLE:ONLY
' Verification (2026-12-15): the twin of v97_b1_byref in plain QB64 (OpenSpec change parameter-passing): no BYREF,
' since a plain variable of the parameter's type is shared, and the copied arguments passed in parentheses or
' through a variable of their own. QB64pe records it; v97_b1 must print the same.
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
Nums b, ub, i, ui, l, ul, q, uq
PRINT b; ub; i; ui; l; ul; q; uq
Reals s, d, f, o
PRINT s; d; f; o
' A string, a fixed-length string, an element of each, a record, a record's member and an element's member.
DIM t AS STRING, fx AS STRING * 5, names(1 TO 2) AS STRING, r AS Rec, rs(1 TO 2) AS Rec, v(1 TO 3) AS LONG
t = "abc": fx = "fixed": names(2) = "bob"
Shout t: Shout names(2)
PRINT t; "|"; names(2)
Five fx
PRINT fx
r.n = 1: r.s = "rec": r.a(2) = 2
Change r: Change rs(2)
PRINT r.n; r.s; r.a(2); rs(2).n; rs(2).s
v(3) = 30
Bump v(3): Bump r.n: Bump rs(2).n
PRINT v(3); r.n; rs(2).n
' A member array's element is shared too.
Small r.a(2)
PRINT r.a(2)
' A whole array.
Fill v()
PRINT v(1); v(2); v(3)
' A FUNCTION's parameter, in an expression and as a statement's argument.
n& = 10
PRINT Twice&(n&); n&
PRINT Twice&(n&) + Twice&(n&); n&
' Copies and in one call: only the marked arguments change.
x& = 1: y& = 2: w$ = "w"
c$ = w$: Both (x&), y&, c$
PRINT x&; y&; w$
' SWAP of two parameters swaps the caller's variables.
x& = 1: y& = 2
Swapper x&, y&
PRINT x&; y&
' A parameter passed on to another parameter, and one that calls itself.
k& = 0
Outer k&
PRINT k&
k& = 0
Count k&, 4
PRINT k&
' The same variable twice: as a copy and shared.
z& = 5
c$ = w$: Both (z&), z&, c$
PRINT z&
SYSTEM

SUB Nums (b AS _BYTE, ub AS _UNSIGNED _BYTE, i AS INTEGER, ui AS _UNSIGNED INTEGER, l AS LONG, ul AS _UNSIGNED LONG, q AS _INTEGER64, uq AS _UNSIGNED _INTEGER64)
    b = b + 100: ub = ub + 100: i = i + 100: ui = ui + 100
    l = l + 100: ul = ul + 100: q = q + 100: uq = uq + 100
END SUB

SUB Reals (s AS SINGLE, d AS DOUBLE, f AS _FLOAT, o AS _OFFSET)
    s = s * 2: d = d * 2: f = f * 2: o = o + 1
END SUB

SUB Shout (s AS STRING)
    s = UCASE$(s) + "!"
END SUB

SUB Five (s AS STRING * 5)
    s = "12345678"
END SUB

SUB Change (x AS Rec)
    x.n = x.n + 50: x.s = x.s + "+": x.a(2) = x.a(2) + 1
END SUB

SUB Bump (x AS LONG)
    x = x + 1
END SUB

SUB Small (x AS INTEGER)
    x = -x
END SUB

SUB Fill (a() AS LONG)
    FOR j = LBOUND(a) TO UBOUND(a)
        a(j) = a(j) + j
    NEXT
END SUB

FUNCTION Twice& (n AS LONG)
    n = n * 2
    Twice& = n
END FUNCTION

SUB Both (a AS LONG, c AS LONG, s AS STRING)
    a = a + 10: c = c + 10: s = s + "!"
    PRINT a; c; s
END SUB

SUB Swapper (a AS LONG, c AS LONG)
    SWAP a, c
END SUB

SUB Outer (n AS LONG)
    n = n + 1
    Bump n
END SUB

SUB Count (total AS LONG, depth AS LONG)
    IF depth = 0 THEN EXIT SUB
    total = total + depth
    Count total, depth - 1
END SUB
