' Draws a background once on an image of its own, then copies it to the screen each frame under the moving sprites.
CONST FRAMES = 90
DIM back AS LONG
DIM ball AS LONG
DIM frame AS LONG
SCREEN _NEWIMAGE(320, 200, 32)
back = MakeBackground(320, 200)
' The background has no transparent pixel, so it is copied without blending, which is faster.
_DONTBLEND back
ball = MakeBall(16)
FOR frame = 1 TO FRAMES
    _LIMIT 60
    _PUTIMAGE (0, 0), back
    _PUTIMAGE (frame * 3, 60), ball
    _PUTIMAGE (frame * 2, 100), ball
    _PUTIMAGE (300 - frame * 3, 140), ball
    _DISPLAY
NEXT
_PRINTSTRING (8, 8), "Done after" + STR$(FRAMES) + " frames."
_DISPLAY
_FREEIMAGE ball
_FREEIMAGE back
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM

' Makes an image of w by h pixels with the sky, the sun and the ground on it, and gives its handle. The image
' still exists after the FUNCTION returns: only _FREEIMAGE frees it.
FUNCTION MakeBackground (w AS LONG, h AS LONG) RETURNS LONG
    DIM img AS LONG
    DIM old AS LONG
    DIM y AS LONG
    img = _NEWIMAGE(w, h, 32)
    old = _DEST
    _DEST img
    FOR y = 0 TO h - 41
        LINE (0, y)-(w - 1, y), _RGB32(90, 140, 255 - y \ 2)
    NEXT
    CIRCLE (w - 50, 40), 20, _RGB32(255, 220, 80)
    PAINT (w - 50, 40), _RGB32(255, 220, 80)
    LINE (0, h - 40)-(w - 1, h - 1), _RGB32(60, 150, 60), BF
    _DEST old
    MakeBackground = img
END FUNCTION

' Makes a red ball of radius r on an image of its own, and gives its handle. The corners stay transparent, as in
' every new 32-bit image.
FUNCTION MakeBall (r AS LONG) RETURNS LONG
    DIM img AS LONG
    DIM old AS LONG
    img = _NEWIMAGE(r * 2, r * 2, 32)
    old = _DEST
    _DEST img
    CIRCLE (r, r), r - 1, _RGB32(220, 40, 40)
    PAINT (r, r), _RGB32(220, 40, 40)
    _DEST old
    MakeBall = img
END FUNCTION
