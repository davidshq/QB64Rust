' Gem Hunt, chapter 4: walk along a corridor to the gem.
OPTION _EXPLICIT
DIM position AS INTEGER
DIM gemAt AS INTEGER
DIM moves AS INTEGER
DIM answer AS STRING

position = 1
gemAt = 8
moves = 0
DO
    ' Draw the corridor: the floor behind, the player, the floor ahead, the gem.
    PRINT "|" + STRING$(position - 1, ".") + "@" + STRING$(gemAt - position - 1, ".") + "*|"
    LINE INPUT "L, R or Q? ", answer
    answer = UCASE$(answer)
    IF answer = "Q" THEN EXIT DO
    IF answer = "R" THEN
        position = position + 1
        moves = moves + 1
    ELSEIF answer = "L" AND position > 1 THEN
        position = position - 1
        moves = moves + 1
    END IF
LOOP UNTIL position = gemAt

IF position = gemAt THEN
    PRINT "You found the gem in"; moves; "moves!"
ELSE
    PRINT "You leave the corridor without the gem."
END IF
END
