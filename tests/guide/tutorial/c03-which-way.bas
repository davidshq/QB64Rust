' Gem Hunt, chapter 3: a choice of passages.
OPTION _EXPLICIT
DIM answer AS STRING

PRINT "You stand where two passages meet."
LINE INPUT "Do you go left or right? ", answer
answer = UCASE$(answer)

IF answer = "LEFT" OR answer = "L" THEN
    PRINT "The passage ends at a wall. Nothing here."
ELSEIF answer = "RIGHT" OR answer = "R" THEN
    PRINT "A gem shines on the floor. You pick it up!"
ELSE
    PRINT "You stay where you are, and nothing happens."
END IF
END
