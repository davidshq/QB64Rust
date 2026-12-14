$CONSOLE:ONLY
' Verification (2026-12-14): the twin of v94_b1_opassign_targets in plain QB64 (OpenSpec change
' compound-assign): each compound assignment in the long form, t = t + (v), with each index that is not a
' constant stored first in a variable (k, k2), as the compound statement evaluates it once. QB64pe records
' it; v94_b1 must print the same.
TYPE Rec
    count AS LONG
    v(1 TO 3) AS INTEGER
END TYPE
DIM SHARED calls AS INTEGER, t(5) AS LONG
DIM a(1 TO 5) AS INTEGER, g(2, 2) AS LONG, r AS Rec, recs(3) AS Rec
' An element, a member, a member array's element, a record element's member, two dimensions.
a(2) = 4: a(2) = a(2) + (1): PRINT a(2)
r.count = 4: r.count = r.count * (3): PRINT r.count
r.v(2) = 1: r.v(2) = r.v(2) - (8): PRINT r.v(2)
recs(1).count = 2: recs(1).count = recs(1).count + (40): PRINT recs(1).count
g(1, 2) = 3: g(1, 2) = g(1, 2) * (5): PRINT g(1, 2)
' A FUNCTION in the index is called once, and the element it chose grows.
a(1) = 0: k = NextSlot%: a(k) = a(k) + (5): PRINT a(1); calls
k = NextSlot%: recs(k).count = recs(k).count + (1): PRINT recs(1).count; calls
' The indexes come before the value, left to right.
k = Mark%(1): a(k) = a(k) + (Mark%(2))
k = Mark%(1): k2 = Mark%(2): g(k, k2) = g(k, k2) * (Mark%(3)): PRINT g(1, 2)
k = Mark%(3): r.v(k) = r.v(k) + (Mark%(4)): PRINT r.v(3)
' A plain variable as the index, and a value that changes it.
i = 2: a(i) = 4: k = i: a(k) = a(k) + (i): PRINT a(2)
i% = 1: a(1) = 0: a(2) = 0: k = i%: a(k) = a(k) + (Bump%(i%)): PRINT a(1); a(2); i%
' In a FUNCTION that calls itself in the value: each call keeps its own index.
PRINT Sum&(4); t(1); t(2); t(3); t(4)
' A run-time error in the value: the handler sees the statement's line.
ON ERROR GOTO Handler
a(3) = 7
10 a(3) = a(3) + (a(99))
PRINT a(3)
' A run-time error in the index: the value is not evaluated.
20 k = Big%: a(k) = a(k) + (Mark%(7))
PRINT a(3)
SYSTEM

Handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

FUNCTION NextSlot%
    calls = calls + 1
    NextSlot% = 1
END FUNCTION

FUNCTION Mark% (x AS INTEGER)
    PRINT "mark"; x
    Mark% = x
END FUNCTION

FUNCTION Bump% (x AS INTEGER)
    x = x + 1
    Bump% = 10
END FUNCTION

FUNCTION Big%
    Big% = 99
END FUNCTION

FUNCTION Sum& (n AS INTEGER)
    IF n = 0 THEN EXIT FUNCTION
    j% = n
    k = j%: t(k) = t(k) + (n + Sum&(n - 1))
    Sum& = t(j%)
END FUNCTION
