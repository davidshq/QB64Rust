$CONSOLE:ONLY
$EXTENSIONS:TRYCATCH

DIM version AS LONG
version = 3
TRY
    IF version > 2 THEN ERROR 100, "The file is of version" + STR$(version)
    PRINT "Loaded."
CATCH
    SELECT CASE ERR
        CASE 53: PRINT "There is no such file."
        CASE 100: PRINT _ERRORMESSAGE$
        CASE ELSE: ERROR ERR, _ERRORMESSAGE$
    END SELECT
END TRY
END
