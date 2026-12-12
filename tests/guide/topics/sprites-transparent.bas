' Draws pictures with transparent parts over stripes: a PNG that keeps the alpha of each pixel, and a BMP whose
' background color is made transparent with _CLEARCOLOR.
DIM ball AS LONG
DIM ship AS LONG
DIM magenta AS _UNSIGNED LONG
DIM n AS LONG
SCREEN _NEWIMAGE(400, 130, 32)
ball = _LOADIMAGE("ball.png", 32)
ship = _LOADIMAGE("ship.bmp", 32)
IF ball >= -1 OR ship >= -1 THEN
    PRINT "Cannot load ball.png or ship.bmp"
    END
END IF
FOR n = 0 TO 3
    Stripes(n * 100 + 10, 20)
NEXT
' A PNG keeps the alpha of each pixel: the ring around the ball is half transparent.
_PUTIMAGE (34, 28), ball
Label(0, "ball.png", "")
' A BMP has no alpha, so its magenta background is drawn too.
_PUTIMAGE (134, 28), ship
Label(1, "ship.bmp", "")
' _CLEARCOLOR makes each magenta pixel of the image transparent.
magenta = _RGB32(255, 0, 255)
_CLEARCOLOR magenta, ship
_PUTIMAGE (234, 28), ship
Label(2, "ship.bmp", "clear color")
' With blending off, _PUTIMAGE copies the pixels as they are, transparent ones too.
_DONTBLEND
_PUTIMAGE (334, 28), ball
_BLEND
Label(3, "ball.png", "_DONTBLEND")
_FREEIMAGE ball
_FREEIMAGE ship
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM

' Draws ten stripes, 8 pixels wide and 48 high, with their top left corner at (x, y).
SUB Stripes (x AS LONG, y AS LONG)
    DIM i AS LONG
    FOR i = 0 TO 9
        IF i MOD 2 = 0 THEN
            LINE (x + i * 8, y)-(x + i * 8 + 7, y + 47), _RGB32(240, 200, 60), BF
        ELSE
            LINE (x + i * 8, y)-(x + i * 8 + 7, y + 47), _RGB32(40, 110, 60), BF
        END IF
    NEXT
END SUB

' Writes two lines of text under panel n.
SUB Label (n AS LONG, top AS STRING, bottom AS STRING)
    _PRINTSTRING (n * 100 + 10, 76), top
    _PRINTSTRING (n * 100 + 10, 92), bottom
END SUB
