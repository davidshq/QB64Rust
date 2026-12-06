' Load a sound once, then play it each time Space is pressed. Esc ends.
DIM jump AS LONG, k AS STRING

jump = _SNDOPEN("jump.wav")
IF jump = 0 THEN
    PRINT "jump.wav could not be loaded."
    SYSTEM
END IF

PRINT "Press Space to play the sound, Esc to end."
DO
    k = INKEY$
    IF k = " " THEN _SNDPLAY jump
    _LIMIT 30
LOOP UNTIL k = CHR$(27)
_SNDCLOSE jump
SYSTEM
