$CONSOLE:ONLY
' Variables of one name in different blocks are different variables, whatever their types.
TYPE Point
    x AS LONG
END TYPE
TYPE Label
    text AS STRING
END TYPE
ENUM Hue
    Red
    Green
    Blue
END ENUM
DIM k AS LONG
FOR k = 1 TO 2
    IF k = 1 THEN
        DIM v AS LONG = 11
        PRINT v
    ELSE
        DIM v AS STRING = "eleven"
        PRINT v
    END IF
NEXT
IF k = 3 THEN
    DIM v AS Point
    v.x = 5
    PRINT v.x
END IF
IF k = 3 THEN
    DIM v AS Label
    v.text = "label"
    PRINT v.text
END IF
IF k = 3 THEN
    DIM v AS Hue = Hue.Blue
    PRINT ENUMNAME$(v)
END IF
IF k = 3 THEN
    DIM v(2) AS LONG
    v(1) = 6
    PRINT v(1); UBOUND(v)
END IF
IF k = 3 THEN
    DIM v(4) AS LONG
    v(1) = 7
    PRINT v(1); UBOUND(v)
END IF
FOR v AS LONG = 1 TO 2: PRINT v;: NEXT
PRINT
FOR EACH v AS STRING IN ["a", "b"]: PRINT v;: NEXT v
PRINT
FOR k = 1 TO 3: Counted: NEXT
SYSTEM

SUB Counted
    DIM i AS LONG
    FOR i = 1 TO 1
        STATIC n AS LONG
        n = n + 1
        PRINT n;
    NEXT
    IF i = 2 THEN
        STATIC n AS STRING
        n = n + "s"
        PRINT n
    END IF
END SUB
