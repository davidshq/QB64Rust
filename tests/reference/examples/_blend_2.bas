$CONSOLE:ONLY
DIM spot AS LONG, bg AS LONG, s AS LONG, d AS LONG
PRINT "source blends, destination blends, pixel"
spot = _NEWIMAGE(1, 1, 32)
_DONTBLEND spot
_DEST spot: CLS , _RGBA32(255, 255, 255, 128)
bg = _NEWIMAGE(1, 1, 32)
_SOURCE bg
FOR s = 0 TO 1
    FOR d = 0 TO 1
        IF s THEN _BLEND spot ELSE _DONTBLEND spot
        IF d THEN _BLEND bg ELSE _DONTBLEND bg
        _DEST bg: CLS , _RGB32(0, 0, 255)
        _PUTIMAGE (0, 0), spot, bg
        _DEST _CONSOLE
        PRINT s; d; HEX$(POINT(0, 0))
    NEXT
NEXT
END
