$CONSOLE:ONLY
DIM img AS LONG, signed AS LONG, unsigned AS _UNSIGNED LONG
img = _NEWIMAGE(4, 4, 32)
_DEST img: _SOURCE img
PSET (1, 1), _RGB32(255, 0, 0)
_DEST _CONSOLE
signed = _RGB32(255, 0, 0)
unsigned = _RGB32(255, 0, 0)
PRINT signed; unsigned
PRINT POINT(1, 1) = signed; POINT(1, 1) = unsigned
END
