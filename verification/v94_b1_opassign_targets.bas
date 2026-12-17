$EXTENSIONS:OPASSIGN
$CONSOLE:ONLY
' Verification (2026-12-14): the targets of +=, -= and *=, and how often they are evaluated (OpenSpec change
' compound-assign; spec language/compound-assignment, "The targets of a compound assignment" and "The target
' of a compound assignment is evaluated once"). QB64pe rejects every $EXTENSIONS line; this program is judged
' by its output in tests\verification\diverged\. Its twin v94_b2_opassign_targets_twin writes each statement
' in the long form with each index that is not a constant stored first in a variable, and QB64pe records it:
' the output must be the same.
TYPE Rec
    count AS LONG
    v(1 TO 3) AS INTEGER
END TYPE
DIM SHARED calls AS INTEGER, t(5) AS LONG
DIM a(1 TO 5) AS INTEGER, g(2, 2) AS LONG, r AS Rec, recs(3) AS Rec
' An element, a member, a member array's element, a record element's member, two dimensions.
a(2) = 4: a(2) += 1: PRINT a(2)
r.count = 4: r.count *= 3: PRINT r.count
r.v(2) = 1: r.v(2) -= 8: PRINT r.v(2)
recs(1).count = 2: recs(1).count += 40: PRINT recs(1).count
g(1, 2) = 3: g(1, 2) *= 5: PRINT g(1, 2)
' A FUNCTION in the index is called once, and the element it chose grows.
a(1) = 0: a(NextSlot%) += 5: PRINT a(1); calls
recs(NextSlot%).count += 1: PRINT recs(1).count; calls
' The indexes come before the value, left to right.
a(Mark%(1)) += Mark%(2)
g(Mark%(1), Mark%(2)) *= Mark%(3): PRINT g(1, 2)
r.v(Mark%(3)) += Mark%(4): PRINT r.v(3)
' A plain variable as the index, and a value that changes it.
i = 2: a(i) = 4: a(i) += i: PRINT a(2)
i% = 1: a(1) = 0: a(2) = 0: a(i%) += Bump%(i%): PRINT a(1); a(2); i%
' In a FUNCTION that calls itself in the value: each call keeps its own index.
PRINT Sum&(4); t(1); t(2); t(3); t(4)
' A run-time error in the value: the handler sees the statement's line.
ON ERROR GOTO Handler
a(3) = 7
10 a(3) += a(99)
PRINT a(3)
' A run-time error in the index: the value is not evaluated.
20 a(Big%) += Mark%(7)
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
    t(j%) += n + Sum&(n - 1)
    Sum& = t(j%)
END FUNCTION
