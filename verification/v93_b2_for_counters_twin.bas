$CONSOLE:ONLY
' Verification (2026-12-13): the twin of v93_b1_for_counters in plain QB64 (OpenSpec change
' declare-with-value): each counter declared with DIM before its loop, under a name of its own where two
' loops share a name. QB64pe records it; v93_b1 must print the same.
OPTION _EXPLICIT
DIM i AS INTEGER, x AS DOUBLE, b AS _BYTE, u AS _UNSIGNED LONG, r AS LONG, c AS SINGLE, j AS INTEGER
FOR i = 1 TO 3: PRINT i;: NEXT i
PRINT
FOR x = 0.5 TO 1.5 STEP 0.5: PRINT x;: NEXT
PRINT
FOR b = 10 TO 1 STEP -4: PRINT b;: NEXT
PRINT
FOR u = 4294967290 TO 4294967295 STEP 2: PRINT u;: NEXT
PRINT
FOR r = 1 TO 2
    FOR c = 1 TO 2
        PRINT r * 10 + c;
    NEXT c
NEXT r
PRINT
FOR j = 1 TO 2
    Count j + 1
    PRINT "module"; j
NEXT
SYSTEM

SUB Count (n AS INTEGER)
    DIM i AS INTEGER
    FOR i = 1 TO n: PRINT i;: NEXT
    PRINT
END SUB
