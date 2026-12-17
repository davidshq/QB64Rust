$CONSOLE:ONLY
' Verification (2026-12-14): several results with lists and maps, and run-time errors in a statement that takes
' several results, the language extensions RETURNVALUE and COLLECTIONS (OpenSpec change return-value). QB64pe
' rejects the $EXTENSIONS line and has no lists, so this program is judged by its diverged output alone.
$EXTENSIONS:RETURNVALUE, COLLECTIONS
DIM names AS LIST OF STRING, total AS LONG, ages AS MAP OF STRING TO LONG, counts AS LIST OF LONG
DIM a(3) AS LONG, q AS LONG, r AS LONG
' A list as a result, beside a number.
names, total = Split3("ann,bo,cy")
PRINT names.Count; total; names[0]; names[2]
' An item of a list and of a map as targets.
counts.Add 0
counts.Add 0
q, counts[1] = DivMod(17, 5)
PRINT q; counts[1]
ages["ann"] = 1
q, ages["bo"] = DivMod(9, 4)
PRINT ages.Count; ages["bo"]
ON ERROR GOTO Handler
' Error 9 in an argument passed by reference: the call is not made and each target gets 0, as q = Twice&(a(k))
' with one result stores 0; then the error is serviced.
a(0) = 12
q = 1: r = 2: k = 7
10 q, r = DivMod(a(k), 5)
PRINT "after 10:"; q; r
' Error 9 in a target's index: that target is not stored, and RESUME NEXT goes on with the next target.
q = 1: r = 2
20 q, a(k), r = Three(17)
PRINT "after 20:"; q; r
' Error 11 in both of RETURN's values: one statement, so the error is serviced once and the results are set.
q = 1: r = 2
30 q, r = DivMod(17, 0)
PRINT "after 30:"; q; r
SYSTEM

Handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

FUNCTION Split3 (txt AS STRING) RETURNS (parts AS LIST OF STRING, n AS LONG)
    DIM start AS LONG, at AS LONG
    start = 1
    DO
        at = INSTR(start, txt, ",")
        IF at = 0 THEN EXIT DO
        parts.Add MID$(txt, start, at - start)
        start = at + 1
    LOOP
    parts.Add MID$(txt, start)
    RETURN parts, parts.Count
END FUNCTION

FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
    RETURN a \ b, a MOD b
END FUNCTION

FUNCTION Three (n AS LONG) RETURNS (first AS LONG, second AS LONG, third AS LONG)
    RETURN n, n + 1, n + 2
END FUNCTION
