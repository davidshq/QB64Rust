OPTION _EXPLICIT
DIM tile(1 TO 3, 1 TO 5) AS STRING
DIM mapLine AS STRING
DIM r AS INTEGER
DIM c AS INTEGER
DIM gems AS INTEGER

FOR r = 1 TO 3
    READ mapLine
    PRINT mapLine
    FOR c = 1 TO 5
        tile(r, c) = MID$(mapLine, c, 1)
        IF tile(r, c) = "*" THEN gems = gems + 1
    NEXT
NEXT
PRINT "This map has"; gems; "gems."
PRINT "The tile at row 2, column 4 is " + tile(2, 4)
END

DATA "#####"
DATA "#*.*#"
DATA "#####"
