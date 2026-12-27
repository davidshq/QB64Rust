' TEST: check-fail
' What a test before a `TRY` block shows of a value `OR NOTHING` in its `FINALLY` part and after the block (design D8 of
' `try-finally`): it holds in the part unless the `TRY` or `CATCH` part assigns to the name, and after the block unless
' the `FINALLY` part does.
$CONSOLE:ONLY
$EXTENSIONS:REFTYPES, DIMINIT, TRYCATCH
REF TYPE City
    cname AS STRING
END TYPE
DIM a AS City OR NOTHING, b AS City OR NOTHING, c AS City OR NOTHING, d AS City OR NOTHING
IF a <> NOTHING THEN
    IF b <> NOTHING THEN
        IF c <> NOTHING THEN
            TRY
                PRINT a.cname; b.cname; c.cname
                b = NOTHING
                b = NEW City
            CATCH
                PRINT a.cname
                PRINT b.cname ' error
                c = NOTHING
                c = NEW City
            FINALLY
                PRINT a.cname
                PRINT b.cname ' error
                PRINT c.cname ' error
                a = NOTHING
                d = NEW City
            END TRY
            PRINT b.cname; c.cname; d.cname ' error: b, when the TRY part failed on the line between
            PRINT a.cname ' error
        END IF
    END IF
END IF
' An `EXIT FOR` goes through the part too.
IF a <> NOTHING THEN
    IF b <> NOTHING THEN
        DO
            TRY
                EXIT DO
            FINALLY
                a = NOTHING
            END TRY
        LOOP
        PRINT b.cname
        PRINT a.cname ' error
    END IF
END IF
