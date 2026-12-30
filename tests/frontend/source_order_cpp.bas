' TEST: cpp-next
' What the order of the edition `next` costs: a string is copied only before a part that calls a procedure, so the
' first four statements copy nothing. Then one copies the string, one the record and the array, and the last finds
' its element again after the call.
$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
TYPE City
    n AS LONG
    s AS STRING
END TYPE
DIM SHARED t AS STRING, q AS City, a(1 TO 2) AS LONG
PRINT t + INKEY$
PRINT t + "x" = LEFT$(t, 2)
Show(q, a(), LEN(t))
q.n = LEN(t)
PRINT t + Change()
Show(q, a(), LEN(Change()))
a(1) = LEN(Change())
SUB Show (c AS City, v() AS LONG, n AS LONG)
    PRINT c.s; v(1); n
END SUB
FUNCTION Change RETURNS STRING
    t = "new"
    RETURN t
END FUNCTION
