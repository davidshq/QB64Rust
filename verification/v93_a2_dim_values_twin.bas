$CONSOLE:ONLY
' Verification (2026-12-13): the twin of v93_a1_dim_values in plain QB64 (OpenSpec change declare-with-value):
' each DIM with a value written as a DIM and an assignment on the same line. QB64pe records it; v93_a1 must
' print the same.
TYPE Pt
    x AS INTEGER
    y AS INTEGER
END TYPE
DIM i AS INTEGER: i = 2.7
DIM d AS DOUBLE: d = 1 / 4: DIM s AS STRING: s = "ab" + "c"
DIM f AS STRING * 4: f = "xyz12"
DIM g AS STRING * 4: g = "ab"
DIM p AS Pt
p.x = 3: p.y = 4
DIM q AS Pt: q = p: DIM w AS LONG: w = q.x * 100 + q.y
PRINT i; d; s; "["; f; "]["; g; "]"; q.x; q.y; w
DIM SHARED total AS LONG: total = 10
Show
FOR k = 1 TO 3
    DIM n AS LONG: n = k * 10
    n = n + 1
    PRINT n;
NEXT
PRINT
ON ERROR GOTO Fail
DIM a(10) AS INTEGER
10 DIM bad AS INTEGER: bad = a(11)
PRINT "after"; bad
SYSTEM
Fail:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

SUB Show
    PRINT "total"; total
END SUB
