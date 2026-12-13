$CONSOLE:ONLY
DIM img AS LONG, pic AS LONG
img = _NEWIMAGE(8, 8, 32)
pic = _LOADIMAGE("missing.png", 32)
PRINT "The handle is"; pic
_PUTIMAGE (0, 0), pic, img
PRINT "Not reached"
END
