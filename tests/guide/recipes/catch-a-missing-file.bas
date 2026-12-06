$CONSOLE:ONLY
DIM problem AS INTEGER, volume AS INTEGER

volume = 50 ' the setting used when there is no settings file

' From here on, a run-time error jumps to the label Trouble instead of ending the program.
ON ERROR GOTO Trouble

problem = 0
OPEN "settings.txt" FOR INPUT AS #1
IF problem = 0 THEN
    INPUT #1, volume
    CLOSE #1
ELSE
    PRINT "Could not read settings.txt: error"; problem; "("; _ERRORMESSAGE$(problem); ")"
    PRINT "Using the defaults."
END IF
PRINT "Volume:"; volume
SYSTEM

Trouble:
problem = ERR ' remember which error it was
RESUME NEXT ' and go on with the line after the one that failed
