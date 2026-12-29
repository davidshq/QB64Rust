' Whole numbers in the edition `next`: they compute in 64 bits, a store checks the range, and they compare by value.
$CONSOLE:ONLY
TYPE Small
    b AS _BYTE
    marks AS LIST OF INTEGER
END TYPE
DIM days AS INTEGER, n AS LONG, u AS _UNSIGNED LONG, q AS _INTEGER64, m AS LONG, v AS _UNSIGNED _INTEGER64
DIM i AS INTEGER, b AS _UNSIGNED _BYTE, x AS LONG, k AS LONG, c AS LONG, h AS _UNSIGNED LONG, four AS _BIT * 4
DIM r AS Small, l AS LIST OF INTEGER, ages AS MAP OF INTEGER TO _BYTE, a(3) AS INTEGER, o AS _OFFSET
' The type of a result.
days = 30: PRINT days * 24 * 60 * 60 * 1000
n = -2: u = 1: PRINT n + u; -u
v = 5: PRINT v - 3; v * 3; v \ 2; v MOD 3
i = 32767: PRINT i + 1; i * i; -i - 2
four = -8: PRINT -four; four * four
o = 5: PRINT o * 3 - 20
n = -7: PRINT n \ 2; n MOD 2; n MOD -2; v MOD n
v = 18446744073709551615: PRINT v; v - 1; v \ 3
' Compared by value.
n = -2: v = 1: PRINT n < u; n < v; v > n; n = v; n <> v; v <= n
SELECT CASE v
    CASE n: PRINT "no"
    CASE -5 TO n: PRINT "no"
    CASE IS > n: PRINT "above"
END SELECT
' The low bits, and a hash that wraps.
u = 4294901760: c = _CAST(LONG, u): PRINT c
q = 2166136261: h = (q * 16777619) AND &HFFFFFFFF: PRINT h
' Errors: each leaves its target as it was.
FOR k = 1 TO 24
    n = 100000: i = 7: b = 7: x = -1: q = 9223372036854775807: m = -1: v = 5: r.b = 7: a(1) = 7
    PRINT k;
    TRY
        SELECT CASE k
            CASE 1: PRINT q + 1
            CASE 2: q = -q - 1: PRINT q MOD m;
            CASE 3: q = -q - 1: PRINT q \ m
            CASE 4: PRINT v - 6
            CASE 5: n = n * n
            CASE 6: b = x
            CASE 7: Show(n)
            CASE 8: PRINT Half(n)
            CASE 9: PRINT q * 2
            CASE 10: q = -q - 1: PRINT -q
            CASE 11: PRINT q - x
            CASE 12: v = 18446744073709551615: PRINT v + 1
            CASE 13: PRINT v * x
            CASE 14: PRINT v \ x
            CASE 15: r.b = n
            CASE 16: a(1) = n
            CASE 17: l.Add(n)
            CASE 18: ages[n] = 1
            CASE 19: ages[1] = n
            CASE 20: i += 32767
            CASE 21: i = 300 * 300
            CASE 22: r.marks.Add(n)
            CASE 23: v = x
            CASE 24: PRINT x MOD 0
        END SELECT
        PRINT "no error"
    CATCH
        PRINT "error"; ERR; n; i; b; r.b; a(1); l.Count; ages.Count; r.marks.Count
    END TRY
NEXT
SYSTEM
SUB Show (i AS INTEGER)
    PRINT "shown"; i
END SUB
FUNCTION Half (n AS LONG) RETURNS INTEGER
    RETURN n \ 2
END FUNCTION
