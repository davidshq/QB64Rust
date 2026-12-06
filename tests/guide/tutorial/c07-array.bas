OPTION _EXPLICIT
DIM gemName(1 TO 3) AS STRING
DIM i AS INTEGER

gemName(1) = "ruby"
gemName(2) = "diamond"
gemName(3) = "sapphire"

FOR i = 1 TO 3
    PRINT "Gem"; i; "is a " + gemName(i) + "."
NEXT
END
