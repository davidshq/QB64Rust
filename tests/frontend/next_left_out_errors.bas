' TEST: check-fail-next
' Forms that the edition `next` refuses: `GOSUB` and its label for an event, declarations without a type,
' a FUNCTION's result named twice or with `AS`, and a SUB with the name of a library's procedure.
$EXTENSIONS:QB64RUST
DECLARE LIBRARY
    SUB abort ()
END DECLARE
DIM a(3) AS LONG, n AS LONG
' GOSUB.
GOSUB there
ON n GOSUB there, there
ON TIMER(1) GOSUB there
ON KEY(1) GOSUB there
ON STRIG(0) GOSUB there
there:
RETURN
' Events that are not supported.
ON PEN Quiet
ON COM(1) Quiet
ON UEVENT Quiet
' No type.
COMMON untyped
REDIM grown(3)
' This is fine: a whole array as an argument.
Show(a())
SYSTEM

SUB Show (x() AS LONG)
    SHARED nameless
    STATIC kept
    PRINT x(1)
END SUB

SUB Quiet
END SUB

FUNCTION Both& (k AS LONG) RETURNS LONG
    RETURN k
END FUNCTION

FUNCTION Older (k AS LONG) AS LONG
    RETURN k
END FUNCTION

SUB abort
END SUB
