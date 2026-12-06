OPTION _EXPLICIT
DIM f AS INTEGER
DIM best AS INTEGER

' Write a number to a file.
f = FREEFILE
OPEN "best.txt" FOR OUTPUT AS #f
PRINT #f, 42
CLOSE #f

' Read it back, if the file is there.
IF _FILEEXISTS("best.txt") THEN
    f = FREEFILE
    OPEN "best.txt" FOR INPUT AS #f
    INPUT #f, best
    CLOSE #f
    PRINT "The best count in the file is"; best
END IF
END
