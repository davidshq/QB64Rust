$CONSOLE:ONLY
' Verification (2026-12-15): the twin of v97_a1_copies in plain QB64 (OpenSpec change parameter-passing): each
' number passed in parentheses, and each string and record through a variable of its own. A string variable in
' parentheses, and even s + "", is still passed by reference in QB64pe.
' QB64pe records it; v97_a1 must print the same.
TYPE Rec
    n AS LONG
    s AS STRING
    f AS STRING * 4
    a(1 TO 3) AS INTEGER
    t(1 TO 2) AS STRING
END TYPE
DIM b AS _BYTE, ub AS _UNSIGNED _BYTE, i AS INTEGER, ui AS _UNSIGNED INTEGER
DIM l AS LONG, ul AS _UNSIGNED LONG, q AS _INTEGER64, uq AS _UNSIGNED _INTEGER64
DIM s AS SINGLE, d AS DOUBLE, f AS _FLOAT, o AS _OFFSET
b = 1: ub = 2: i = 3: ui = 4: l = 5: ul = 6: q = 7: uq = 8
s = 1.5: d = 2.5: f = 3.5: o = 9
' Each numeric type: the procedure changes its copy, and the caller's variable keeps its value.
Nums (b), (ub), (i), (ui), (l), (ul), (q), (uq)
PRINT b; ub; i; ui; l; ul; q; uq
Reals (s), (d), (f), (o)
PRINT s; d; f; o
' An element and a member are copies too.
DIM v(1 TO 3) AS LONG, r AS Rec
v(2) = 20: r.n = 30
Bump (v(2)): Bump (r.n)
PRINT v(2); r.n
' A string, a fixed-length string, and a string element.
DIM t AS STRING, fx AS STRING * 5, names(1 TO 2) AS STRING
t = "abc": fx = "fixed": names(1) = "ann"
c$ = t: Shout c$: c$ = fx: Shout c$: c$ = names(1): Shout c$
PRINT t; "|"; fx; "|"; names(1)
c$ = t: Pad c$
PRINT t; "|"
' A record with a string, a fixed-length string and member arrays.
r.s = "rec": r.f = "four": r.a(2) = 7: r.t(1) = "one"
DIM r2 AS Rec: r2 = r: Change r2
PRINT r.n; r.s; "|"; r.f; r.a(2); r.t(1)
DIM rs(1 TO 2) AS Rec
rs(2).n = 5: rs(2).s = "elem"
r2 = rs(2): Change r2
PRINT rs(2).n; rs(2).s
' A FUNCTION's parameter is a copy, and the FUNCTION may change it.
n& = 10: w$ = "word"
c$ = w$: PRINT Twice&((n&)); n&; Rev$(c$); w$
' A procedure that calls itself changes its own copy at each level.
k& = 4
Down (k&)
PRINT k&
' The copy is made at every call, a STATIC SUB's too.
c$ = t: Again c$: c$ = t: Again c$
PRINT t
SYSTEM

SUB Nums (b AS _BYTE, ub AS _UNSIGNED _BYTE, i AS INTEGER, ui AS _UNSIGNED INTEGER, l AS LONG, ul AS _UNSIGNED LONG, q AS _INTEGER64, uq AS _UNSIGNED _INTEGER64)
    b = b + 100: ub = ub + 100: i = i + 100: ui = ui + 100
    l = l + 100: ul = ul + 100: q = q + 100: uq = uq + 100
    PRINT b; ub; i; ui; l; ul; q; uq
END SUB

SUB Reals (s AS SINGLE, d AS DOUBLE, f AS _FLOAT, o AS _OFFSET)
    s = s * 2: d = d * 2: f = f * 2: o = o + 1
    PRINT s; d; f; o
END SUB

SUB Bump (x AS LONG)
    x = x + 1
    PRINT x;
END SUB

SUB Shout (s AS STRING)
    s = UCASE$(s) + "!"
    PRINT s; " ";
END SUB

SUB Pad (s AS STRING)
    s = s + SPACE$(3)
    PRINT LEN(s);
END SUB

SUB Change (x AS Rec)
    x.n = 99: x.s = "changed": x.f = "FOUR": x.a(2) = -7: x.t(1) = "ONE"
    PRINT x.n; x.s; "|"; x.f; x.a(2); x.t(1)
END SUB

FUNCTION Twice& (n AS LONG)
    n = n * 2
    Twice& = n
END FUNCTION

FUNCTION Rev$ (s AS STRING)
    IF LEN(s) <= 1 THEN Rev$ = s: EXIT FUNCTION
    first$ = LEFT$(s, 1)
    s = MID$(s, 2)
    c$ = s: Rev$ = Rev$(c$) + first$
END FUNCTION

SUB Down (k AS LONG)
    IF k = 0 THEN EXIT SUB
    k = k - 1
    Down (k)
    PRINT k;
END SUB

SUB Again (s AS STRING) STATIC
    s = s + "+"
    c = c + 1
    PRINT s; c
END SUB
