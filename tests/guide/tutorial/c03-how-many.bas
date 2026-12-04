OPTION _EXPLICIT
DIM gems AS INTEGER
INPUT "How many gems will you hunt for"; gems
IF gems > 10 THEN
    PRINT "That is a long hunt."
ELSE
    PRINT "That is a short hunt."
END IF
IF gems < 1 THEN PRINT "But you will not find much."
END
