$CONSOLE:ONLY
' A CONST computes as a statement does: each expression stands in a CONST and in a statement.
DIM n AS LONG, f AS _FLOAT, s AS SINGLE, u AS _UNSIGNED LONG
CONST c = 2 ^ 3 ^ 2: PRINT c; 2 ^ 3 ^ 2
CONST third = 1 / 3: PRINT third; third = 1 / 3
CONST half = 8 / 2: DIM a(half) AS LONG: PRINT UBOUND(a)
CONST tenth = .1: f = tenth: PRINT f = 0.1F0; tenth = .1
s = tenth: PRINT s = tenth
CONST a1 = .1 + .2, a2 = .1! + .2!, a3 = .1F0 + .2F0
PRINT a1 = .1 + .2; a2 = CDBL(.1! + .2!); a3 = CDBL(.1F0 + .2F0)
CONST b1 = 7 \ 2, b2 = -7 \ 2, b3 = -7 MOD 4, b4 = 10 / 4, b5 = 7 / 2 * 2
PRINT b1 = 7 \ 2; b2 = -7 \ 2; b3 = -7 MOD 4; b4 = 10 / 4; b5 = 7 / 2 * 2
PRINT b1; b2; b3; b4; b5
CONST d1 = &HFFFF, d2 = -&HFF, d3 = &HFFFFFFFF AND NOT 1, d4 = NOT 5, d5 = NOT 5~%%, d6 = 5~% EQV 3, d7 = 1 IMP 0
PRINT d1; d2; d3; d4; d5; d6; d7
PRINT d3 = (&HFFFFFFFF AND NOT 1); d4 = NOT 5; d5 = NOT 5~%%; d6 = (5~% EQV 3); d7 = (1 IMP 0)
CONST e1 = 1 _ANDALSO 2, e2 = 0 _ORELSE 0, e3 = _NEGATE 0.4, e4 = .4 _ANDALSO 1
CONST e5 = 0 _ANDALSO 1 / 0, e6 = 2 _ORELSE 1 \ 0
PRINT e1; e2; e3; e4; .4 _ANDALSO 1; e5; e6
CONST g1 = +5, g2 = - -5, g3 = 5 - -3, g4 = 5 + +3, g5 = 5 - - -3, g6 = 2 ^ -1, g7 = -2 ^ 2, g8 = 2 * - -3, g9 = +-3
PRINT g1; g2; g3; g4; g5; g6; g7; g8; g9
CONST h1 = 2 < 3, h2 = -2 < 1~&, h3 = .1! = .1, h4 = 1 / 3 = .3333333333333333
PRINT h1; h2; h3; h4; 1 / 3 = .3333333333333333
CONST i1 = 18446744073709551615, i2 = 18446744073709551615 - 1, i3 = -9223372036854775807 - 1, i4 = 9223372036854775807
PRINT i1; i2; i3; i4
' The functions: rounded correctly, and in the type that a statement gives.
CONST j1 = SQR(2), j2 = ABS(-2.5), j3 = INT(-2.5), j4 = FIX(-2.5), j5 = _CEIL(2.1), j6 = _ROUND(2.5), j7 = SGN(-3), j8 = _PI
PRINT j1 = SQR(2); j2; j3; j4; j5; j6; j7; j8 = _PI
CONST k1 = _RGB32(255, 0, 0), k2 = _RED32(&HFF102030), k3 = ASC("A"), k4 = CHR$(66) + "c", k5 = ABS(-5), k6 = 8 ROOT 3
u = k1: PRINT k1; u = _RGB32(255, 0, 0); k2; k3; k4; k5; k6
CONST k7 = NOT _RGB32(0, 0, 0): PRINT k7; NOT _RGB32(0, 0, 0)
' With a type or a suffix.
CONST l1 AS LONG = 8 / 2, l2% = 1E3, l3 AS SINGLE = .1, l4 AS _FLOAT = .1, l5# = 1 / 3, l6 AS _UNSIGNED _BYTE = 255, l7! = 5
f = .1: PRINT l1; l2%; l3 = .1; l4 = f; l5 = 1 / 3; l6; l7; l2% + 0
CONST m1 = third * 3, m2 = l3 + 0: PRINT m1; m2 = CDBL(l3)
' A constant without a type is a number as if written.
n = half + 1: PRINT n; half / 8; c MOD 10
Count: Count: PRINT
' A chain groups from the left with ROOT too.
CONST o1 = 64 ROOT 2 ^ 2: PRINT o1
SYSTEM
SUB Count
    STATIC k AS LONG = 6 / 2, t AS SINGLE = .1, w AS STRING = "x" + "y", z AS _UNSIGNED LONG = &HFFFFFFFF
    k = k + 1
    PRINT k; t = .1; w; z;
END SUB
