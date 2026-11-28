' The window under a display scale: its inside has the screen's size in pixels, read back by Windows'
' GetClientRect, and _DESKTOPWIDTH and _DESKTOPHEIGHT are the primary display's pixels, Windows' GetSystemMetrics
' (tests/sandbox/README.md). At 125% QB64pe's build printed 0 twice (DIVERGENCES-QB64PE.md D-079); at 100% it
' should print the same as this project's, which is not run yet.
DECLARE DYNAMIC LIBRARY "user32"
    FUNCTION GetClientRect& (BYVAL hwnd AS _OFFSET, BYVAL rect AS _OFFSET)
    FUNCTION GetSystemMetrics& (BYVAL index AS LONG)
END DECLARE
DIM cr(3) AS LONG
SCREEN _NEWIMAGE(640, 400, 32)
_DELAY 1
r& = GetClientRect(_WINDOWHANDLE, _OFFSET(cr(0)))
OPEN "out.txt" FOR OUTPUT AS #1
PRINT #1, "the window's inside is 640 by 400 pixels:"; cr(2) = 640 AND cr(3) = 400
PRINT #1, "the desktop's size is the display's in pixels:"; _DESKTOPWIDTH = GetSystemMetrics(0) AND _DESKTOPHEIGHT = GetSystemMetrics(1)
CLOSE #1
SYSTEM
