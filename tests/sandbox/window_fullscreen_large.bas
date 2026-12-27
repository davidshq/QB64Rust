' _FULLSCREEN with a screen larger than the display fills it, by Windows' GetClientRect (tests/sandbox/README.md).
' Before DIVERGENCES-QB64PE.md D-120 the window stayed as it was.
DECLARE DYNAMIC LIBRARY "user32"
    FUNCTION GetClientRect& (BYVAL hwnd AS _OFFSET, BYVAL rect AS _OFFSET)
    FUNCTION GetSystemMetrics& (BYVAL index AS LONG)
END DECLARE
DIM cr(3) AS LONG
SCREEN _NEWIMAGE(3000, 2000, 32): _DELAY 1
_FULLSCREEN
_DELAY 3
r& = GetClientRect(_WINDOWHANDLE, _OFFSET(cr(0)))
OPEN "out.txt" FOR OUTPUT AS #1
PRINT #1, "_FULLSCREEN:"; _FULLSCREEN; "the window fills the display:"; cr(2) = GetSystemMetrics(0) AND cr(3) = GetSystemMetrics(1)
CLOSE #1
SYSTEM
