$CONSOLE:ONLY
' Verification (OpenSpec change console-without-window, design D6): the mouse pointer words in a program with no
' window. Each is followed by _MOUSEHIDDEN, _MOUSEDISABLED and ERR. libqb sets the pointer through the window
' code, which a console program never starts, so each does nothing.
ON ERROR GOTO h
PRINT "1. start"; _MOUSEHIDDEN; _MOUSEDISABLED; ERR
_MOUSEHIDE
PRINT "2. hide"; _MOUSEHIDDEN; _MOUSEDISABLED; ERR
_MOUSESHOW
PRINT "3. show"; _MOUSEHIDDEN; _MOUSEDISABLED; ERR
_MOUSESHOW "CROSSHAIR"
PRINT "4. show crosshair"; _MOUSEHIDDEN; _MOUSEDISABLED; ERR
_MOUSEMOVE 1, 1
PRINT "5. move"; _MOUSEHIDDEN; _MOUSEDISABLED; ERR
_MOUSECURSOR 0
PRINT "6. cursor"; _MOUSEHIDDEN; _MOUSEDISABLED; ERR
PRINT "7. input"; _MOUSEINPUT; ERR
SYSTEM
h:
PRINT "[error"; ERR; "]";
RESUME NEXT
