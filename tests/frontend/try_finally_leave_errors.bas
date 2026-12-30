' TEST: check-fail
' Nothing leaves a `FINALLY` part (spec `language/try-blocks`, "Leaving the FINALLY part"): each statement on the lines
' marked "error". An `EXIT` of a loop or a `SELECT` inside the part, a `GOTO` inside it, `END`, `SYSTEM` and `RUN` are free.
$EXTENSIONS:TRYCATCH, RETURNVALUE
FOR i = 1 TO 3
    SELECT CASE i
        CASE 1
            TRY
                x = 1
            FINALLY
                IF x = 1 THEN EXIT FOR ' error
                IF x = 2 THEN _CONTINUE ' error
                IF x = 3 THEN EXIT SELECT ' error
                IF x = 4 THEN EXIT CASE ' error
                IF x = 5 THEN GOTO outside ' error
                ON x GOTO inside, outside ' error
                TRY
                    EXIT FOR ' error
                CATCH
                    GOTO outside ' error
                END TRY
                FOR j = 1 TO 3
                    IF j = 2 THEN _CONTINUE
                    SELECT CASE j
                        CASE 1: EXIT CASE
                        CASE 2: EXIT SELECT
                        CASE 3: EXIT FOR
                    END SELECT
                NEXT
                inside:
                IF x = 6 THEN GOTO inside
                IF x = 7 THEN END
                IF x = 8 THEN SYSTEM
                IF x = 9 THEN RUN
            END TRY
    END SELECT
NEXT
outside:
END
FUNCTION Two (n)
    TRY
        RETURN 1
    CATCH
        EXIT FUNCTION
    FINALLY
        IF n = 1 THEN RETURN 2 ' error
        EXIT FUNCTION ' error
    END TRY
END FUNCTION
SUB One
    DO
        WHILE 1
            TRY
                EXIT DO
            FINALLY
                DO
                    EXIT WHILE ' error
                    EXIT DO
                LOOP
                RETURN ' error
            END TRY
        WEND
    LOOP
END SUB
