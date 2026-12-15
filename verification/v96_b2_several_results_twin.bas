$CONSOLE:ONLY
' Verification (2026-12-14): the twin of v96_b1_several_results in plain QB64 (OpenSpec change return-value): each
' FUNCTION with several results is a SUB whose last parameters take them, set to 0 or empty before the call as
' v96_b1's further results are. Each RETURN a, b evaluates its values into temporaries, sets the results and
' leaves. After the call, the targets are stored left to right. QB64pe records it; v96_b1 must print the same.
TYPE Pt
    x AS LONG
    y AS LONG
END TYPE
DIM p AS Pt, pts(3) AS Pt, v(5) AS LONG, w(5) AS LONG, label AS STRING
DIM t1 AS LONG, t2 AS LONG, ts AS STRING, td AS DOUBLE, tp AS Pt
' Two results, and three of mixed types: a number, a string, a DOUBLE converted to the targets' types.
q& = 0: r& = 0
t2 = 0: DivMod 17, 5, t1, t2: q& = t1: r& = t2
PRINT q&; r&
ok& = 0: w$ = "": half% = 0
ts = "": td = 0: Parse "hi", t1, ts, td: ok& = t1: w$ = ts: half% = td
PRINT ok&; w$; half%
ts = "": td = 0: Parse "", t1, ts, td: ok& = t1: w$ = ts: half% = td
PRINT ok&; "["; w$; "]"; half%
' A record and a string as results, given at the FUNCTION's end.
ts = "": Corner 4, tp, ts: p = tp: label = ts
PRINT p.x; p.y; label
' Results assigned by name; EXIT FUNCTION after one is set gives the other as 0.
q& = 5: r& = 6
t2 = 0: ByName 17, 5, t1, t2: q& = t1: r& = t2
PRINT q&; r&
q& = 5: r& = 6
t2 = 0: Early 1, t1, t2: q& = t1: r& = t2
PRINT q&; r&
' The values are evaluated before any result is set; values that read the results.
t2 = 0: Turn 1, 2, t1, t2: q& = t1: r& = t2
PRINT q&; r&
' A value that goes round: m, n = Swap(m, n).
m& = 1: n& = 2
t2 = 0: Swap2 (m&), (n&), t1, t2: m& = t1: n& = t2
PRINT m&; n&
' Targets that are a member, an element, a record element's member and a variable of another type.
t2 = 0: DivMod 17, 5, t1, t2: p.x = t1: v(1) = t2
t2 = 0: DivMod 7, 2, t1, t2: s! = t1: pts(2).y = t2
PRINT p.x; v(1); pts(2).y; s!
' The order: the arguments, the values left to right, then the targets left to right.
k& = 0
t2 = 0: Noted Arg&(1), t1, t2: k& = t1: w(Idx&(2)) = t2
PRINT k&; w(2)
SYSTEM

SUB DivMod (a AS LONG, b AS LONG, quotient AS LONG, remainder AS LONG)
    quotient = 0
    DIM r1 AS LONG, r2 AS LONG
    r1 = a \ b: r2 = a MOD b
    quotient = r1: remainder = r2: EXIT SUB
END SUB

SUB Parse (txt AS STRING, ok AS LONG, word AS STRING, half AS DOUBLE)
    ok = 0
    DIM r1 AS LONG, r2 AS STRING, r3 AS DOUBLE
    IF LEN(txt) = 0 THEN r1 = 0: r2 = "": r3 = 0: ok = r1: word = r2: half = r3: EXIT SUB
    r1 = -1: r2 = UCASE$(txt): r3 = LEN(txt) * 3 / 4
    ok = r1: word = r2: half = r3: EXIT SUB
END SUB

SUB Corner (n AS LONG, pt AS Pt, tag AS STRING)
    pt.x = 0: pt.y = 0
    pt.x = n
    pt.y = n * 2
    tag = "c" + LTRIM$(STR$(n))
END SUB

SUB ByName (a AS LONG, b AS LONG, quotient AS LONG, remainder AS LONG)
    quotient = 0
    quotient = a \ b
    remainder = a MOD b
END SUB

SUB Early (n AS LONG, quotient AS LONG, remainder AS LONG)
    quotient = 0
    quotient = 9
    IF n = 1 THEN EXIT SUB
    remainder = 7
END SUB

SUB Turn (a AS LONG, b AS LONG, first AS LONG, second AS LONG)
    first = 0
    first = a
    second = b
    DIM r1 AS LONG, r2 AS LONG
    r1 = second: r2 = first
    first = r1: second = r2: EXIT SUB
END SUB

SUB Swap2 (a AS LONG, b AS LONG, first AS LONG, second AS LONG)
    first = 0
    DIM r1 AS LONG, r2 AS LONG
    r1 = b: r2 = a
    first = r1: second = r2: EXIT SUB
END SUB

SUB Noted (a AS LONG, first AS LONG, second AS LONG)
    first = 0
    PRINT "call";
    DIM r1 AS LONG, r2 AS LONG
    r1 = Value&(a): r2 = Value&(a + 1)
    first = r1: second = r2: EXIT SUB
END SUB

FUNCTION Arg& (n AS LONG)
    PRINT "arg"; n;
    Arg& = n
END FUNCTION

FUNCTION Value& (n AS LONG)
    PRINT "value"; n;
    Value& = n * 10
END FUNCTION

FUNCTION Idx& (n AS LONG)
    PRINT "index"; n
    Idx& = n
END FUNCTION
