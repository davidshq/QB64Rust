' Gem Hunt, chapter 2: the player's name and the size of the hunt.
OPTION _EXPLICIT
DIM playerName AS STRING
DIM gems AS INTEGER
DIM points AS INTEGER

PRINT "G E M   H U N T"
PRINT
LINE INPUT "What is your name? ", playerName
INPUT "How many gems will you hunt for"; gems
points = gems * 10
PRINT
PRINT "Good luck, " + playerName + "."
PRINT "Each gem is worth 10 points, so"; gems; "gems are worth"; points; "points."
END
