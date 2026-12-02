' The words the QB64pe wiki marks as Windows only, on Linux, those that need a window (studies/58, R2): the
' window's place, the desktop's image, the lock keys, dropped files and printing an image. On Windows the lock
' keys and the printer change the machine, so the program measures nothing there.
$IF WIN THEN
    $CONSOLE:ONLY
    PRINT "measured on Linux only"
    SYSTEM
$ELSE
    $CONSOLE
    ON ERROR GOTO handler
    SCREEN _NEWIMAGE(320, 200, 32)
    _DEST _CONSOLE
    _SCREENMOVE 100, 80
    _DELAY 0.5
    PRINT "_SCREENX, _SCREENY"; _SCREENX; _SCREENY; e
    img& = _SCREENIMAGE
    PRINT "_SCREENIMAGE size is the desktop's"; _WIDTH(img&) = _DESKTOPWIDTH; _HEIGHT(img&) = _DESKTOPHEIGHT; e
    _SOURCE img&
    PRINT "_SCREENIMAGE pixel"; HEX$(POINT(0, 0)); e
    _SOURCE 0
    c = _CAPSLOCK: n = _NUMLOCK: s = _SCROLLLOCK
    _CAPSLOCK _TOGGLE
    _NUMLOCK _TOGGLE
    _SCROLLLOCK _TOGGLE
    _DELAY 0.2
    PRINT "lock keys toggled"; c = _CAPSLOCK; n = _NUMLOCK; s = _SCROLLLOCK; e
    _CAPSLOCK ON
    _DELAY 0.2
    PRINT "_CAPSLOCK ON"; _CAPSLOCK; e
    _ACCEPTFILEDROP ON
    PRINT "_ACCEPTFILEDROP"; _ACCEPTFILEDROP; _TOTALDROPPEDFILES; "["; _DROPPEDFILE$; "]"; e
    _FINISHDROP
    _ACCEPTFILEDROP OFF
    PRINT "_ACCEPTFILEDROP OFF"; _ACCEPTFILEDROP; e
    _PRINTIMAGE img&
    PRINT "_PRINTIMAGE"; e
    SYSTEM

    handler:
    e = ERR
    RESUME NEXT
$END IF
