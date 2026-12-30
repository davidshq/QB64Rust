' TEST: check-ok-next
' Blocks of which neither holds the other may declare one name, with any type (edition `next`): one block of each kind.
$EXTENSIONS:QB64RUST
TYPE Point
    v AS LONG
END TYPE
DIM k AS LONG
IF k = 0 THEN
    DIM x AS LONG
    x = 1
ELSEIF k = 1 THEN
    DIM x AS STRING
    x = "a"
ELSE
    DIM x(3) AS DOUBLE
    x(1) = 1.5
END IF
IF k = 0 THEN DIM x AS LONG: x = 2 ELSE DIM x AS STRING: x = "b"
FOR k = 1 TO 2
    DIM x AS Point
    x.v = 3
    IF x.v = 3 THEN PRINT x.v
NEXT
FOR x AS INTEGER = 1 TO 2
    PRINT x
NEXT
DO
    DIM x AS LONG
    x = x + 1
LOOP UNTIL k > 0
WHILE k < 0
    DIM x AS STRING
    x = "c"
WEND
SELECT CASE k
    CASE 1
        DIM x AS LONG
        x = 4
    CASE ELSE
        DIM x AS STRING
        x = "d"
END SELECT
TRY
    DIM x AS LONG
    x = 5
CATCH
    DIM x AS STRING
    x = "e"
FINALLY
    DIM x AS DOUBLE
    x = 6
END TRY
' The branches of a `$IF` are no blocks.
$IF WIN OR LINUX THEN
    DIM y AS LONG
$END IF
y = 7
Count
SUB Count
    DIM i AS LONG
    FOR i = 1 TO 1
        STATIC n AS LONG
        n = n + 1
    NEXT
    IF i = 0 THEN
        STATIC n AS STRING
        n = "f"
    END IF
END SUB
