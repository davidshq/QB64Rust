$CONSOLE:ONLY
' Verification (OpenSpec change console-without-window, design D6): the BIOS keyboard bytes at &H417 and &H497
' in a program with no window. libqb fills them from the window's modifier keys, which a console program never
' has.
DEF SEG = 0
PRINT "1."; PEEK(&H417); PEEK(&H418); PEEK(&H497)
_CAPSLOCK _TOGGLE
PRINT "2."; PEEK(&H417); PEEK(&H497)
DEF SEG
SYSTEM
