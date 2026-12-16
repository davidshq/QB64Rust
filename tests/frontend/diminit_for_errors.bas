' TEST: check-fail
' Spec language/control-flow, "A FOR line that declares its counter", "The scope of a declared FOR counter" and
' "Names a declared FOR counter cannot take" (OpenSpec change declare-with-value).
$EXTENSIONS:DIMINIT
FOR i AS INTEGER = 1 TO 3
NEXT
PRINT i
DIM i AS LONG

DIM k AS LONG
FOR k AS INTEGER = 1 TO 3
NEXT

FOR j AS INTEGER = 1 TO 2
    FOR j AS INTEGER = 1 TO 2
    NEXT
NEXT

FOR s AS STRING = 1 TO 2
NEXT
FOR n% AS INTEGER = 1 TO 2
NEXT
FOR m AS LONG = 1 TO m
NEXT
FOR r.m AS LONG = 1 TO 2
NEXT
FOR q(1) AS LONG = 1 TO 2
NEXT

' A bad value still declares the counter: the body's use is no error, the use after the loop is.
FOR e AS INTEGER = "a" TO 2
    PRINT e
NEXT
PRINT e

SUB Count (p AS LONG)
    FOR p AS LONG = 1 TO 2
    NEXT
END SUB

' The main module's counter `i` is known only inside its loop, so `SHARED` cannot reach it.
SUB Show
    SHARED i AS INTEGER
END SUB

' Nor can `SHARED` bring back the name of a counter that the SUB's own loop declared.
SUB Again
    FOR k AS INTEGER = 1 TO 2
    NEXT
    SHARED k AS INTEGER
END SUB

' Nor can an array take the name after the loop, nor a `REDIM`.
SUB Arrays
    FOR c AS INTEGER = 1 TO 2
    NEXT
    DIM c(2) AS INTEGER
    FOR d AS INTEGER = 1 TO 2
    NEXT
    REDIM d(2) AS INTEGER
END SUB
