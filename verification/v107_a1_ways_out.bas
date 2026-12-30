$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
OPTION _EXPLICIT
' Every way out of a TRY block with a FINALLY part, from every place in it. One line of output for each pair, with a word
' at each step: a part in small letters when it starts, "rest" for what stands after the block in its CASE, "selected"
' after the SELECT, "after" at the label and "looped" after the NEXT. Places: 1 the TRY part, 2 the CATCH part, 3 the TRY
' part of a block inside the TRY part, 4 the CATCH part of that one, 5 the TRY part of an inner block with no CATCH.
DIM way AS LONG, place AS LONG, n AS LONG
DIM names(0 TO 8) AS STRING
FOR way = 0 TO 8
    READ names(way)
NEXT
DATA end,RETURN 5,EXIT FUNCTION,EXIT FOR,_CONTINUE,EXIT CASE,EXIT SELECT,GOTO after,ERROR
FOR place = 1 TO 5
    PRINT "Place"; place
    FOR way = 0 TO 8
        PRINT names(way); ":";
        TRY
            n = Go(way, place)
            PRINT " gives"; n
        CATCH
            PRINT " raises"; ERR
        END TRY
    NEXT
NEXT
SYSTEM

FUNCTION Go (way AS LONG, place AS LONG) RETURNS LONG
    DIM i AS LONG
    Go = 1
    FOR i = 1 TO 2
        PRINT i;
        SELECT CASE i
            CASE 1, 2
                TRY
                    PRINT "try";
                    IF place = 1 THEN
                        IF way = 1 THEN RETURN 5
                        IF way = 2 THEN EXIT FUNCTION
                        IF way = 3 THEN EXIT FOR
                        IF way = 4 THEN _CONTINUE
                        IF way = 5 THEN EXIT CASE
                        IF way = 6 THEN EXIT SELECT
                        IF way = 7 THEN GOTO after
                        IF way = 8 THEN ERROR 100
                    ELSEIF place = 2 THEN
                        ERROR 50
                    ELSEIF place = 5 THEN
                        TRY
                            PRINT " inner";
                            IF way = 1 THEN RETURN 5
                            IF way = 2 THEN EXIT FUNCTION
                            IF way = 3 THEN EXIT FOR
                            IF way = 4 THEN _CONTINUE
                            IF way = 5 THEN EXIT CASE
                            IF way = 6 THEN EXIT SELECT
                            IF way = 7 THEN GOTO after
                            IF way = 8 THEN ERROR 100
                        FINALLY
                            PRINT " inner-finally";
                        END TRY
                    ELSE
                        TRY
                            PRINT " inner";
                            IF place = 4 THEN ERROR 51
                            IF way = 1 THEN RETURN 5
                            IF way = 2 THEN EXIT FUNCTION
                            IF way = 3 THEN EXIT FOR
                            IF way = 4 THEN _CONTINUE
                            IF way = 5 THEN EXIT CASE
                            IF way = 6 THEN EXIT SELECT
                            IF way = 7 THEN GOTO after
                            IF way = 8 THEN ERROR 100
                        CATCH
                            PRINT " inner-catch"; ERR;
                            IF place = 4 THEN
                                IF way = 1 THEN RETURN 5
                                IF way = 2 THEN EXIT FUNCTION
                                IF way = 3 THEN EXIT FOR
                                IF way = 4 THEN _CONTINUE
                                IF way = 5 THEN EXIT CASE
                                IF way = 6 THEN EXIT SELECT
                                IF way = 7 THEN GOTO after
                                IF way = 8 THEN ERROR 100
                            END IF
                        FINALLY
                            PRINT " inner-finally";
                        END TRY
                    END IF
                    PRINT " try-ends";
                CATCH
                    PRINT " catch"; ERR;
                    IF place = 2 THEN
                        IF way = 1 THEN RETURN 5
                        IF way = 2 THEN EXIT FUNCTION
                        IF way = 3 THEN EXIT FOR
                        IF way = 4 THEN _CONTINUE
                        IF way = 5 THEN EXIT CASE
                        IF way = 6 THEN EXIT SELECT
                        IF way = 7 THEN GOTO after
                        IF way = 8 THEN ERROR 100
                    END IF
                    PRINT "catch-ends";
                FINALLY
                    PRINT " finally";
                END TRY
                PRINT " rest";
        END SELECT
        PRINT " selected";
        after:
        PRINT " after";
    NEXT
    PRINT " looped";
    Go = 2
END FUNCTION
