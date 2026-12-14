$EXTENSIONS:DIMINIT
$CONSOLE:ONLY
' Verification (2026-12-13): FOR lines that declare their counter (OpenSpec change declare-with-value; spec
' language/control-flow, "A FOR line that declares its counter" and "The scope of a declared FOR counter").
' QB64pe rejects it, at the first AS; this program is judged by its output in tests\verification\diverged\.
' Its twin v93_b2_for_counters_twin declares each counter with DIM under another name, and QB64pe records it:
' the output must be the same.
OPTION _EXPLICIT
' Counters of several types, with STEP; two loops of i, of different types and of the same type.
FOR i AS INTEGER = 1 TO 3: PRINT i;: NEXT i
PRINT
FOR i AS DOUBLE = 0.5 TO 1.5 STEP 0.5: PRINT i;: NEXT
PRINT
FOR b AS _BYTE = 10 TO 1 STEP -4: PRINT b;: NEXT
PRINT
FOR u AS _UNSIGNED LONG = 4294967290 TO 4294967295 STEP 2: PRINT u;: NEXT
PRINT
' Nested loops.
FOR r AS LONG = 1 TO 2
    FOR c AS SINGLE = 1 TO 2
        PRINT r * 10 + c;
    NEXT c
NEXT r
PRINT
' A loop at module level that calls a SUB with a loop of the same name: each has its own counter.
FOR i AS INTEGER = 1 TO 2
    Count i + 1
    PRINT "module"; i
NEXT
SYSTEM

SUB Count (n AS INTEGER)
    FOR i AS INTEGER = 1 TO n: PRINT i;: NEXT
    PRINT
END SUB
