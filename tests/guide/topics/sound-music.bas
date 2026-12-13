' Loops a tune under the game's sounds. P pauses the music and goes on, S stops it, L starts it again from its
' beginning, Space plays a sound over it, Esc ends.
DIM tune AS LONG
DIM blip AS LONG
DIM k AS STRING
tune = _SNDOPEN("tune.wav")
blip = _SNDOPEN("blip.wav")
IF tune = 0 OR blip = 0 THEN
    PRINT "Cannot open tune.wav or blip.wav"
    END
END IF
' The music plays quieter than the sounds, so that they stand out.
_SNDVOL tune, 0.4
_SNDLOOP tune
PRINT "P pauses or goes on, S stops, L loops again, Space plays a sound. Esc ends."
DO
    _LIMIT 30
    k = UCASE$(INKEY$)
    SELECT CASE k
        CASE "P"
            ' _SNDLOOP goes on from where the pause left the music. _SNDPLAY would too, but it stops the looping.
            IF _SNDPLAYING(tune) THEN _SNDPAUSE tune ELSE _SNDLOOP tune
        CASE "S"
            _SNDSTOP tune
        CASE "L"
            _SNDSTOP tune
            _SNDLOOP tune
        CASE " "
            _SNDPLAYCOPY blip, 0.8
    END SELECT
    LOCATE 3, 1
    IF _SNDPLAYING(tune) THEN
        PRINT "The music is playing.    "
    ELSE
        PRINT "The music is not playing."
    END IF
LOOP UNTIL k = CHR$(27)
_SNDCLOSE tune
_SNDCLOSE blip
SYSTEM
