' PUT to a file open with ACCESS WRITE goes to the place it names, and leaves the rest of the file as it was.
$CONSOLE:ONLY
DIM b AS STRING * 2
b = "ab"
digits
OPEN "v102_a1.tmp" FOR BINARY ACCESS WRITE AS #1
PUT #1, 3, b
PRINT "binary, byte 3:"; SEEK(1); LOF(1)
PUT #1, , b
PRINT "and after it:"; SEEK(1); LOF(1)
CLOSE #1
show
digits
OPEN "v102_a1.tmp" FOR RANDOM ACCESS WRITE AS #1 LEN = 2
PUT #1, 2, b
PRINT "random, record 2:"; SEEK(1); LOF(1)
CLOSE #1
show
digits
OPEN "v102_a1.tmp" FOR APPEND AS #1
PRINT #1, "end";
PRINT "append:"; SEEK(1); LOF(1)
CLOSE #1
show
KILL "v102_a1.tmp"
OPEN "v102_a1.tmp" FOR BINARY ACCESS WRITE AS #1
PUT #1, 1, b
PRINT "a new file:"; LOF(1)
CLOSE #1
show
KILL "v102_a1.tmp"
SYSTEM

SUB digits
    OPEN "v102_a1.tmp" FOR OUTPUT AS #1
    PRINT #1, "0123456789";
    CLOSE #1
END SUB

SUB show
    OPEN "v102_a1.tmp" FOR INPUT AS #1
    LINE INPUT #1, l$
    CLOSE #1
    PRINT l$
END SUB
