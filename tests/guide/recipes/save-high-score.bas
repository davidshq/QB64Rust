$CONSOLE:ONLY
CONST SCORE_FILE = "highscore.txt"

' Start this demonstration with no saved score.
IF _FILEEXISTS(SCORE_FILE) THEN KILL SCORE_FILE

' Three games in a row, each with its final score.
FinishGame 800
FinishGame 1250
FinishGame 1100
SYSTEM

SUB FinishGame (score AS LONG)
    DIM best AS LONG
    best = LoadBest
    PRINT "Score:"; score; "- best so far:"; best
    IF score > best THEN
        SaveBest score
        PRINT "  A new best score, saved."
    END IF
END SUB

FUNCTION LoadBest& ()
    DIM best AS LONG
    IF _FILEEXISTS(SCORE_FILE) THEN
        OPEN SCORE_FILE FOR INPUT AS #1
        INPUT #1, best
        CLOSE #1
    END IF
    LoadBest& = best
END FUNCTION

SUB SaveBest (best AS LONG)
    OPEN SCORE_FILE FOR OUTPUT AS #1
    WRITE #1, best
    CLOSE #1
END SUB
