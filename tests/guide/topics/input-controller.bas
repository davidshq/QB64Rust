' Lists the input devices, then shows which buttons of the first game controller are down and where its first two
' axes stand, until Esc.
DIM d AS LONG
DIM pad AS LONG
DIM b AS LONG
DIM down AS STRING
PRINT "Devices:"
FOR d = 1 TO _DEVICES
    PRINT d; _DEVICE$(d)
    IF pad = 0 AND LEFT$(_DEVICE$(d), 12) = "[CONTROLLER]" THEN pad = d
NEXT
IF pad = 0 THEN
    PRINT "No game controller is attached."
    END
END IF
IF _LASTAXIS(pad) < 2 THEN
    PRINT "The controller has fewer than two axes."
    END
END IF
PRINT "Press the controller's buttons and move its stick. Esc ends."
DO
    _LIMIT 30
    ' Take every event the controller has waiting; _BUTTON and _AXIS then read it as the last one left it.
    DO WHILE _DEVICEINPUT(pad): LOOP
    down = ""
    FOR b = 1 TO _LASTBUTTON(pad)
        IF _BUTTON(b) THEN down = down + STR$(b)
    NEXT
    LOCATE 12, 1
    PRINT "Buttons down:"; down; SPACE$(40)
    PRINT USING "Axis 1: ##.##   Axis 2: ##.##"; _AXIS(1); _AXIS(2)
LOOP UNTIL INKEY$ = CHR$(27)
SYSTEM
