' Plays a short sound each time Space is pressed. _SNDPLAYCOPY plays a copy, so presses close together overlap
' instead of starting the sound again. + and - change the volume; Esc ends.
DIM blip AS LONG
DIM volume AS SINGLE
DIM k AS STRING
' Open the sound once, at the start, not at each press.
blip = _SNDOPEN("blip.wav")
IF blip = 0 THEN
    PRINT "Cannot open blip.wav"
    END
END IF
volume = 0.5
PRINT "Space plays the sound. + and - change the volume. Esc ends."
DO
    _LIMIT 30
    k = INKEY$
    SELECT CASE k
        CASE " "
            _SNDPLAYCOPY blip, volume
        CASE "+"
            volume = _CLAMP(volume + 0.1, 0, 1)
        CASE "-"
            volume = _CLAMP(volume - 0.1, 0, 1)
    END SELECT
    LOCATE 3, 1
    PRINT USING "Volume: #.#"; volume
LOOP UNTIL k = CHR$(27)
_SNDCLOSE blip
SYSTEM
