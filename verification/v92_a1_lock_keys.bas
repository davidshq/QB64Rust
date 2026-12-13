$CONSOLE:ONLY
' Verification (OpenSpec change console-without-window, design D6): the lock keys in a program with no window,
' before and after _CAPSLOCK _TOGGLE. libqb reads and toggles them through the window code, which a console
' program never starts, so nothing is set and nothing toggles.
ON ERROR GOTO h
PRINT "1."; _CAPSLOCK; _NUMLOCK; _SCROLLLOCK
_CAPSLOCK _TOGGLE
PRINT "2."; _CAPSLOCK; ERR
_CAPSLOCK ON
PRINT "3."; _CAPSLOCK; ERR
_NUMLOCK _TOGGLE
_SCROLLLOCK _TOGGLE
PRINT "4."; _NUMLOCK; _SCROLLLOCK; ERR
SYSTEM
h:
PRINT "[error"; ERR; "]"
RESUME NEXT
