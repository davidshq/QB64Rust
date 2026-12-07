$EXTENSIONS:MODULES
MODULE Words
EXPORT Count
SUB Count (n AS LONG)
    DIM i AS LONG
    i = 1
again:
    GOSUB show
    i = i + 1
    IF i <= n THEN GOTO again
    PRINT "done"
    EXIT SUB
show:
    PRINT i;
    RETURN
END SUB
