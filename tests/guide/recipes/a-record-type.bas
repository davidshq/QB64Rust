$CONSOLE:ONLY
' A player: several values kept together under one name.
TYPE Player
    nickname AS STRING * 10
    score AS LONG
    lives AS INTEGER
END TYPE

DIM team(1 TO 3) AS Player, best AS Player, i AS INTEGER

team(1).nickname = "Rocket": team(1).score = 1200: team(1).lives = 2
team(2).nickname = "Comet": team(2).score = 3400: team(2).lives = 0
team(3).nickname = "Nova": team(3).score = 2100: team(3).lives = 3

FOR i = 1 TO 3
    PRINT team(i).nickname; team(i).score; team(i).lives
    IF team(i).score > best.score THEN best = team(i)
NEXT
PRINT "Best: "; RTRIM$(best.nickname); ", with"; best.score; "points"
SYSTEM
