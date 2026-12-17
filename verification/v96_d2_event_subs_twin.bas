$CONSOLE:ONLY
' Verification (2026-12-14): the twin of v96_d1_event_subs in plain QB64 (OpenSpec change return-value): the same
' timer, key and joystick-button handlers, each a SUB, with EXIT SUB for v96_d1's bare RETURN. QB64pe records it;
' v96_d1 must print the same.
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
    IF ticks < 3 THEN EXIT SUB
    TIMER OFF
    PRINT "off"
END SUB

SUB Pressed (n AS INTEGER)
    PRINT "pressed"; n
END SUB
