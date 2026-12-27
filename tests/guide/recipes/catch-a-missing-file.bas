$CONSOLE:ONLY
$EXTENSIONS:TRYCATCH
DIM volume AS INTEGER

volume = 50 ' the setting used when there is no settings file

TRY
    OPEN "settings.txt" FOR INPUT AS #1
    INPUT #1, volume
CATCH
    PRINT "Could not read settings.txt: "; _ERRORMESSAGE$
    PRINT "Using the defaults."
END TRY
CLOSE
PRINT "Volume:"; volume
SYSTEM
