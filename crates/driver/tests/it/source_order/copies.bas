' Early copies in a loop, with and without an error in a later argument: memory must not grow.
$CONSOLE:ONLY
$UNSTABLE:TYPEFIELDS
TYPE Named
    n AS LONG
    s AS STRING
END TYPE
TYPE Owner
    s AS STRING
    _DYNAMIC v(0 TO 1) AS LONG
END TYPE
DIM SHARED t AS STRING, q AS Named, o AS Owner, l AS LIST OF LONG, m AS MAP OF LONG TO STRING, a(0 TO 3000) AS LONG
DIM SHARED w(0 TO 9) AS STRING, r(0 TO 9) AS Named, ow(0 TO 9) AS Owner, k AS LONG, i AS LONG, shown AS LONG, errors AS LONG
t = STRING$(10000, "x"): q.s = t: o.s = t
REDIM o.v(0 TO 3000) AS LONG
FOR i = 0 TO 9: w(i) = LEFT$(t, 1000): r(i).s = w(i): ow(i).s = w(i): REDIM ow(i).v(0 TO 300) AS LONG: NEXT
FOR i = 1 TO 3000: l.ADD(i): NEXT
FOR i = 1 TO 100: m[i] = LEFT$(t, 100): NEXT
FOR k = 1 TO 6000
    TRY
        ShowAll(t, q, o, l, m, a(), w(), r(), ow(), ASC(Part(k MOD 2)))
    CATCH
        errors = errors + 1
    END TRY
    IF t = t + Part(0) THEN shown = shown + 1
    IF LEFT$(t, 9000 + LEN(Part(0))) = "" THEN PRINT "wrong"
    SELECT CASE t
        CASE Part(1): PRINT "wrong"
    END SELECT
    Selected()
NEXT
PRINT shown; errors
SYSTEM

FUNCTION Part (n AS LONG) RETURNS STRING
    RETURN STRING$(n, "p")
END FUNCTION

SUB Selected
    SELECT CASE t
        CASE Part(1): PRINT "wrong"
        CASE t: EXIT SUB
    END SELECT
END SUB

SUB ShowAll (t AS STRING, q AS Named, o AS Owner, l AS LIST OF LONG, m AS MAP OF LONG TO STRING, a() AS LONG, w() AS STRING, r() AS Named, ow() AS Owner, x AS LONG)
    shown = shown + 1
END SUB
