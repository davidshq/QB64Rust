$EXTENSIONS:DIMINIT
$CONSOLE:ONLY
' Verification (2026-12-13): DIM with a value (OpenSpec change declare-with-value; spec
' language/arrays-and-types, "A DIM item with a value" and "When and in which order DIM values are assigned").
' QB64pe rejects it, at the first value; this program is judged by its output in tests\verification\diverged\.
' Its twin v93_a2_dim_values_twin writes each value as a DIM and an assignment, and QB64pe records it: the
' output must be the same.
TYPE Pt
    x AS INTEGER
    y AS INTEGER
END TYPE
' A number converted to the variable's type, a DOUBLE, a string, several items on one line.
DIM i AS INTEGER = 2.7
DIM d AS DOUBLE = 1 / 4, s AS STRING = "ab" + "c"
' A fixed-length string: cut to its length, or padded with blanks.
DIM f AS STRING * 4 = "xyz12"
DIM g AS STRING * 4 = "ab"
' A record, copied from another; an item that reads the item before it.
DIM p AS Pt
p.x = 3: p.y = 4
DIM q AS Pt = p, w AS LONG = q.x * 100 + q.y
PRINT i; d; s; "["; f; "]["; g; "]"; q.x; q.y; w
' DIM SHARED: the SUB sees the value.
DIM SHARED total AS LONG = 10
Show
' A DIM in a loop assigns its value on each pass.
FOR k = 1 TO 3
    DIM n AS LONG = k * 10
    n = n + 1
    PRINT n;
NEXT
PRINT
' A run-time error in a value: ERL is the DIM's line number, and the variable keeps 0.
ON ERROR GOTO Fail
DIM a(10) AS INTEGER
10 DIM bad AS INTEGER = a(11)
PRINT "after"; bad
SYSTEM
Fail:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

SUB Show
    PRINT "total"; total
END SUB
