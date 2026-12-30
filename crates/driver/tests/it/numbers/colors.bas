' 32-bit colors in the edition `next`: each is an `_UNSIGNED LONG`, also when it is read back.
$CONSOLE:ONLY
$COLOR:32
DIM c AS _UNSIGNED LONG, pic AS LONG
pic = _NEWIMAGE(20, 20, 32)
_DEST pic: _SOURCE pic
c = _RGB32(255, 0, 0): PSET (1, 1), c: PSET (2, 2), Red
LINE (3, 3)-(5, 5), _RGB32(0, 0, 255), BF
_DEST _CONSOLE
PRINT c; POINT(1, 1) = c; POINT(2, 2) = Red; POINT(4, 4) = _RGB32(0, 0, 255)
PRINT _RED32(c); _ALPHA32(c); _BLUE32(c)
SYSTEM
