' Runs the tests of hardware_drawing.h; the exit code is the number of failed checks. The direct calls run in the first
' call of SUB _GL. Then the program draws with hardware images itself, and SUB _GL reads what each frame shows at
' (10, 20), (60, 20), (110, 20), (160, 20) and (210, 20).
$CONSOLE
DECLARE LIBRARY "hardware_drawing"
    SUB hardware_drawing_gl ()
    FUNCTION hardware_drawing_calls& ()
    SUB hardware_drawing_frame (what AS STRING, want AS STRING)
    FUNCTION hardware_drawing_finish& ()
END DECLARE
SCREEN _NEWIMAGE(320, 200, 32)
CLS , _RGB32(0, 0, 255)
_DISPLAY
frame "the software screen", "BBBBB"

red& = plain&(_RGB32(255, 0, 0))
green& = plain&(_RGB32(0, 255, 0))
unseen& = plain&(_RGBA32(0, 0, 0, 0))

_PUTIMAGE (0, 0)-(49, 99), red&
_PUTIMAGE (50, 0)-(99, 99), unseen&
_PUTIMAGE (150, 0)-(199, 99), green&
_DISPLAY
frame "_PUTIMAGE of hardware images", "RBBGB"

' A frame without hardware images shows none.
_DISPLAY
frame "the frame after it", "BBBBB"

_MAPTRIANGLE (0, 0)-(1, 0)-(0, 1), green& TO(0, 0)-(90, 0)-(0, 90)
_DISPLAY
frame "_MAPTRIANGLE in 2D", "GGBBB"

_MAPTRIANGLE (0, 0)-(1, 0)-(0, 1), red& TO(-50, 50, -1)-(50, 50, -1)-(0, -50, -1)
_DEPTHBUFFER _CLEAR
_MAPTRIANGLE (0, 0)-(1, 0)-(0, 1), green& TO(-50, 50, -2)-(.3, 50, -2)-(.3, -50, -2)
_DISPLAY
frame "_MAPTRIANGLE in 3D", "GGGGR"

' Drawing onto a hardware image, which the next frame shows.
canvas& = plain&(_RGB32(255, 255, 255))
_PUTIMAGE (0, 0)-(0, 1), red&, canvas&
_DISPLAY
_PUTIMAGE (0, 0)-(199, 99), canvas&
_DISPLAY
frame "an image drawn on", "RRWWB"

' The hardware images under the software screen, which is then see-through where it is clear.
_DISPLAYORDER _HARDWARE, _SOFTWARE, _GLRENDER
_DONTBLEND
LINE (0, 0)-(99, 99), _RGBA32(0, 0, 0, 0), BF
_PUTIMAGE (0, 0)-(199, 99), green&
_DISPLAY
frame "_HARDWARE under _SOFTWARE", "GGBBB"

' The second layer (destination 1), on top of it.
_DISPLAYORDER _HARDWARE, _SOFTWARE, _HARDWARE1, _GLRENDER
_PUTIMAGE (0, 0)-(199, 99), green&
_PUTIMAGE (50, 0)-(149, 99), red&, 1
_DISPLAY
frame "_HARDWARE1 on top", "GRRBB"

_FREEIMAGE canvas&
_FREEIMAGE red&
_FREEIMAGE green&
_DISPLAY
frame "the images freed", "KKBBB"
SYSTEM hardware_drawing_finish

SUB _GL
    hardware_drawing_gl
END SUB

' Waits until SUB _GL has seen the last frame, then checks it.
SUB frame (what AS STRING, want AS STRING)
    start& = hardware_drawing_calls
    t# = TIMER(.001)
    DO: _LIMIT 100: LOOP UNTIL hardware_drawing_calls > start& + 3 OR TIMER(.001) - t# > 15
    hardware_drawing_frame what + CHR$(0), want + CHR$(0)
END SUB

' A 2 by 2 hardware image of one color.
FUNCTION plain& (c AS _UNSIGNED LONG)
    i& = _NEWIMAGE(2, 2, 32)
    old& = _DEST
    _DEST i&
    _DONTBLEND
    LINE (0, 0)-(1, 1), c, BF
    _DEST old&
    plain& = _COPYIMAGE(i&, 33)
    _FREEIMAGE i&
END FUNCTION
