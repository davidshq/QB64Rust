$EXTENSIONS:TRYCATCH, RETURNVALUE

TRY
    PRINT FirstLine$("no such file.txt")
CATCH
    PRINT "Not read: "; _ERRORMESSAGE$
END TRY
END

' The file is closed after RETURN and after an error, which goes on to the caller.
FUNCTION FirstLine$ (f AS STRING)
    DIM s AS STRING
    TRY
        OPEN f FOR INPUT AS #1
        LINE INPUT #1, s
        RETURN s
    FINALLY
        CLOSE #1
    END TRY
END FUNCTION
