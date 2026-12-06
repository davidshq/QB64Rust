' Switch between a window and full screen with the F key. Esc ends.
DIM k AS STRING
SCREEN _NEWIMAGE(640, 480, 32)
PRINT "Press F to switch full screen on or off, Esc to end."
DO
    k = INKEY$
    IF UCASE$(k) = "F" THEN
        IF _FULLSCREEN THEN _FULLSCREEN _OFF ELSE _FULLSCREEN
    END IF
    _LIMIT 30
LOOP UNTIL k = CHR$(27)
SYSTEM
