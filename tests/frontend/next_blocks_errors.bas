' TEST: check-fail-next
' What a block declares is known only in it (edition `next`): each use and declaration outside is an error.
$EXTENSIONS:QB64RUST
TYPE Point
    v AS LONG
END TYPE
DIM k AS LONG
DIM outer AS LONG
FOR k = 1 TO 3
    DIM total AS LONG
    DIM items(3) AS LONG
    DIM p AS Point
    total = total + k
NEXT
PRINT total
PRINT items(1)
PRINT UBOUND(items)
ERASE items
PRINT p.v
DIM total AS LONG
DIM items(3) AS LONG
IF k = 1 THEN
    DIM outer AS LONG
END IF
IF k = 1 THEN
    WHILE k = 2
        DIM deep AS LONG
    WEND
    PRINT deep
END IF
DIM deep AS STRING
DO
    DIM done AS LONG
    done = 1
LOOP UNTIL done
TRY
    DIM f AS LONG
    f = 1
FINALLY
    PRINT f
END TRY
SELECT CASE k
    CASE 1
        DIM c AS LONG
    CASE 2
        PRINT c
END SELECT
IF k = 1 THEN DIM one AS LONG ELSE PRINT one
IF k = 1 THEN
    DIM SHARED s AS LONG
    COMMON t AS LONG
END IF
Show
SUB Show
    SHARED total AS LONG
    IF 1 THEN
        DIM inner AS LONG
    ELSE
        PRINT inner
    END IF
    PRINT inner
END SUB
