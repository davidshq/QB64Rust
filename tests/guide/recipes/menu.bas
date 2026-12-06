$CONSOLE:ONLY
DIM choice AS STRING

DO
    PRINT
    PRINT "1. Start a new game"
    PRINT "2. Show the rules"
    PRINT "3. Quit"
    LINE INPUT "Your choice: "; choice
    PRINT
    SELECT CASE _TRIM$(choice)
        CASE "1"
            PRINT "Starting a new game..."
        CASE "2"
            PRINT "Guess the number from 1 to 100 in seven tries."
        CASE "3"
            PRINT "Goodbye."
        CASE ELSE
            PRINT "Please type 1, 2 or 3."
    END SELECT
LOOP UNTIL _TRIM$(choice) = "3"
SYSTEM
