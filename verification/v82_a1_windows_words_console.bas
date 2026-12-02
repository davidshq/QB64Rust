$CONSOLE:ONLY
' The words the QB64pe wiki marks as Windows only, on Linux (studies/58, R2): the console words, the printer,
' CHAIN and the desktop's mouse and keyboard. On Windows these change the console, print, start a program or
' click on the desktop, so the program measures nothing there.
$IF WIN THEN
    PRINT "measured on Linux only"
    SYSTEM
$ELSE
    ON ERROR GOTO handler
    _CONSOLETITLE "probe title"
    PRINT "_CONSOLETITLE"; e
    _CONSOLECURSOR _HIDE
    _CONSOLECURSOR _SHOW, 50
    PRINT "_CONSOLECURSOR"; e
    _CONSOLEFONT "Lucida Console", 16
    PRINT "_CONSOLEFONT"; e
    PRINT "_CONSOLEINPUT"; _CONSOLEINPUT
    PRINT "_CINP"; _CINP
    WIDTH 100, 40
    d& = _DEST
    _DEST _CONSOLE
    PRINT "WIDTH 100, 40"; e; "_DEST is the console:"; d& = _CONSOLE; "its size:"; _WIDTH(d&); _HEIGHT(d&)
    LPRINT "to the printer"
    PRINT "LPRINT"; e
    _SCREENCLICK 10, 10
    PRINT "_SCREENCLICK"; e
    _SCREENPRINT "abc"
    PRINT "_SCREENPRINT"; e
    CHAIN "v82_no_such_program.bas"
    PRINT "CHAIN"; e
    SYSTEM

    handler:
    e = ERR
    RESUME NEXT
$END IF
