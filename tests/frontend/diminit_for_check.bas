' TEST: check-ok
' Spec language/control-flow, "A FOR line that declares its counter" and "The scope of a declared FOR counter"
' (OpenSpec change declare-with-value): two loops of one name, nested loops of two names, NEXT with the name,
' STEP, a loop at module level and one in a SUB, all under OPTION _EXPLICIT.
$EXTENSIONS:DIMINIT
OPTION _EXPLICIT
FOR i AS INTEGER = 1 TO 2
    PRINT i;
NEXT i
FOR i AS DOUBLE = 0.5 TO 1 STEP 0.5
    PRINT i;
NEXT
FOR i AS INTEGER = 3 TO 4
    FOR j AS LONG = 1 TO i
        Show i * j
    NEXT j, i

SUB Show (v AS LONG)
    FOR i AS INTEGER = 1 TO v
        PRINT i;
    NEXT
END SUB
