$CONSOLE:ONLY
' Verification (2026-12-14): a timer, a key and a joystick button handled by a SUB where the language extension
' RETURNVALUE is on (OpenSpec change return-value), which refuses the GOSUB label form of ON TIMER, ON KEY and
' ON STRIG. The timer's SUB leaves by a bare RETURN. QB64pe rejects the $EXTENSIONS line, so this program is judged
' by its diverged output. Its twin v96_d2_event_subs_twin is the same program without the line, which QB64pe
' records; the two print the same.
$EXTENSIONS:RETURNVALUE
DIM SHARED ticks AS LONG
ON TIMER(0.1) Tick
ON KEY(1) Pressed 1
ON STRIG(0) Pressed 2
KEY(1) ON
STRIG(0) ON
TIMER ON
start# = TIMER
DO
    _DELAY 0.02
LOOP UNTIL ticks >= 3 OR TIMER - start# > 5
KEY(1) OFF
STRIG(0) OFF
PRINT "ticks"; ticks
SYSTEM

SUB Tick
    ticks = ticks + 1
    PRINT "tick"; ticks
    IF ticks < 3 THEN RETURN
    TIMER OFF
    PRINT "off"
END SUB

SUB Pressed (n AS INTEGER)
    PRINT "pressed"; n
END SUB
