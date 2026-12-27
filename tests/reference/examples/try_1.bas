$CONSOLE:ONLY
$EXTENSIONS:TRYCATCH, RETURNVALUE

DIM title AS STRING
title = "no title"
TRY
    title = FirstLine$("no such file.txt")
    PRINT "Read."
CATCH
    PRINT "Not read: "; _ERRORMESSAGE$
END TRY
CLOSE
PRINT title
END

FUNCTION FirstLine$ (f AS STRING)
    DIM s AS STRING
    OPEN f FOR INPUT AS #1
    LINE INPUT #1, s
    RETURN s
END FUNCTION
