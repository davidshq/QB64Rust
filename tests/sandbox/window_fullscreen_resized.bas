' _FULLSCREEN right after a second SCREEN of another size fills the display, by Windows' GetClientRect
' (tests/sandbox/README.md).
DECLARE DYNAMIC LIBRARY "user32"
    FUNCTION GetClientRect& (BYVAL hwnd AS _OFFSET, BYVAL rect AS _OFFSET)
    FUNCTION GetSystemMetrics& (BYVAL index AS LONG)
END DECLARE
DIM cr(3) AS LONG
SCREEN _NEWIMAGE(640, 480, 32): _DELAY 1: SCREEN _NEWIMAGE(1000, 700, 32)
_FULLSCREEN
_DELAY 3
r& = GetClientRect(_WINDOWHANDLE, _OFFSET(cr(0)))
OPEN "out.txt" FOR OUTPUT AS #1
PRINT #1, "_FULLSCREEN:"; _FULLSCREEN; "the window fills the display:"; cr(2) = GetSystemMetrics(0) AND cr(3) = GetSystemMetrics(1)
CLOSE #1
SYSTEM
