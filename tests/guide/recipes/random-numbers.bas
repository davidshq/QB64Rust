$CONSOLE:ONLY
DIM i AS INTEGER
DIM colors(1 TO 4) AS STRING
colors(1) = "red": colors(2) = "green": colors(3) = "blue": colors(4) = "yellow"

' A fixed seed gives the same numbers on every run, which suits a test.
' A game uses RANDOMIZE TIMER instead, for new numbers each run.
RANDOMIZE 2026

PRINT "Ten dice:";
FOR i = 1 TO 10
    PRINT Roll(1, 6);
NEXT
PRINT

PRINT "A number from 1 to 100:"; Roll(1, 100)
PRINT "A random color: "; colors(Roll(1, 4))
SYSTEM

' A whole number from low to high, each as likely as the others.
FUNCTION Roll% (low AS INTEGER, high AS INTEGER)
    Roll% = low + INT(RND * (high - low + 1))
END FUNCTION
