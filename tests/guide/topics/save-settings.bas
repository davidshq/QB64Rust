$CONSOLE:ONLY
' Keeps a game's settings in a text file of name=value lines, read into a map. A setting the file does not have,
' and every setting when there is no file, keeps its default.
DIM settings AS MAP OF STRING TO STRING

Defaults(BYREF settings)
LoadSettings(BYREF settings, "missing.txt")
PRINT "With no file:"
ShowSettings(settings)

Defaults(BYREF settings)
LoadSettings(BYREF settings, "settings.txt")
PRINT "From settings.txt:"
ShowSettings(settings)

settings["volume"] = "5"
SaveSettings(settings, "settings.txt")
Defaults(BYREF settings)
LoadSettings(BYREF settings, "settings.txt")
PRINT "After the volume was changed to 5 and saved:"
ShowSettings(settings)
SYSTEM

' Sets every setting to its default.
SUB Defaults (BYREF settings AS MAP OF STRING TO STRING)
    settings.Clear()
    settings["volume"] = "8"
    settings["fullscreen"] = "no"
    settings["name"] = "Player"
END SUB

' Reads the settings in file f, if it is there. A line is name=value; spaces around either are dropped. A line
' without =, a line that starts with #, and a name the game does not know are skipped.
SUB LoadSettings (BYREF settings AS MAP OF STRING TO STRING, f AS STRING)
    DIM h AS LONG
    DIM text AS STRING
    DIM equals AS LONG
    DIM setting AS STRING
    IF NOT _FILEEXISTS(f) THEN EXIT SUB
    h = FREEFILE
    OPEN f FOR INPUT AS #h
    DO UNTIL EOF(h)
        LINE INPUT #h, text
        equals = INSTR(text, "=")
        IF equals > 0 AND LEFT$(LTRIM$(text), 1) <> "#" THEN
            setting = LCASE$(_TRIM$(LEFT$(text, equals - 1)))
            IF settings.Has(setting) THEN settings[setting] = _TRIM$(MID$(text, equals + 1))
        END IF
    LOOP
    CLOSE #h
END SUB

' Writes every setting to file f, one name=value line each, in the order of the map.
SUB SaveSettings (settings AS MAP OF STRING TO STRING, f AS STRING)
    DIM h AS LONG
    DIM names AS LIST OF STRING
    DIM i AS LONG
    names = settings.Keys
    h = FREEFILE
    OPEN f FOR OUTPUT AS #h
    FOR i = 0 TO names.Count - 1
        PRINT #h, names[i]; "="; settings[names[i]]
    NEXT
    CLOSE #h
END SUB

' Prints every setting.
SUB ShowSettings (settings AS MAP OF STRING TO STRING)
    DIM names AS LIST OF STRING
    DIM i AS LONG
    names = settings.Keys
    FOR i = 0 TO names.Count - 1
        PRINT "  "; names[i]; " = "; settings[names[i]]
    NEXT
END SUB
