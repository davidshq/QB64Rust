$CONSOLE:ONLY
' Verification (2026-12-14): a FUNCTION with several results, RETURNS (name AS type, ...), given by RETURN a, b and
' taken by q, r = f(...), the language extension RETURNVALUE (OpenSpec change return-value). QB64pe rejects the
' $EXTENSIONS line, so this program is judged by its diverged output. Its twin v96_b2_several_results_twin calls a
' SUB whose last parameters take the results, then stores the targets, and QB64pe records it; the two print the
' same.
$EXTENSIONS:RETURNVALUE
TYPE Pt
    x AS LONG
    y AS LONG
END TYPE
DIM p AS Pt, pts(3) AS Pt, v(5) AS LONG, w(5) AS LONG, label AS STRING
' Two results, and three of mixed types: a number, a string, a DOUBLE converted to the targets' types.
q& = 0: r& = 0
q&, r& = DivMod(17, 5)
PRINT q&; r&
ok& = 0: w$ = "": half% = 0
ok&, w$, half% = Parse("hi")
PRINT ok&; w$; half%
ok&, w$, half% = Parse("")
PRINT ok&; "["; w$; "]"; half%
' A record and a string as results, given at the FUNCTION's end.
p, label = Corner(4)
PRINT p.x; p.y; label
' Results assigned by name; EXIT FUNCTION after one is set gives the other as 0.
q& = 5: r& = 6
q&, r& = ByName(17, 5)
PRINT q&; r&
q& = 5: r& = 6
q&, r& = Early(1)
PRINT q&; r&
' The values are evaluated before any result is set; values that read the results.
q&, r& = Turn(1, 2)
PRINT q&; r&
' A value that goes round: m, n = Swap(m, n).
m& = 1: n& = 2
m&, n& = Swap(m&, n&)
PRINT m&; n&
' Targets that are a member, an element, a record element's member and a variable of another type.
p.x, v(1) = DivMod(17, 5)
s!, pts(2).y = DivMod(7, 2)
PRINT p.x; v(1); pts(2).y; s!
' The order: the arguments, the values left to right, then the targets left to right.
k& = 0
k&, w(Idx&(2)) = Noted(Arg&(1))
PRINT k&; w(2)
SYSTEM

FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
    RETURN a \ b, a MOD b
END FUNCTION

FUNCTION Parse (txt AS STRING) RETURNS (ok AS LONG, word AS STRING, half AS DOUBLE)
    IF LEN(txt) = 0 THEN RETURN 0, "", 0
    RETURN -1, UCASE$(txt), LEN(txt) * 3 / 4
END FUNCTION

FUNCTION Corner (n AS LONG) RETURNS (pt AS Pt, tag AS STRING)
    pt.x = n
    pt.y = n * 2
    tag = "c" + LTRIM$(STR$(n))
END FUNCTION

FUNCTION ByName (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
    quotient = a \ b
    remainder = a MOD b
END FUNCTION

FUNCTION Early (n AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
    quotient = 9
    IF n = 1 THEN EXIT FUNCTION
    remainder = 7
END FUNCTION

FUNCTION Turn (a AS LONG, b AS LONG) RETURNS (first AS LONG, second AS LONG)
    first = a
    second = b
    RETURN second, first
END FUNCTION

FUNCTION Swap (a AS LONG, b AS LONG) RETURNS (first AS LONG, second AS LONG)
    RETURN b, a
END FUNCTION

FUNCTION Noted (a AS LONG) RETURNS (first AS LONG, second AS LONG)
    PRINT "call";
    RETURN Value&(a), Value&(a + 1)
END FUNCTION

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
