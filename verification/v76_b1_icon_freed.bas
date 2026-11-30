$CONSOLE
' Verification (D-082, QB64pe commit 9fdb51be7): _ICON from the program's thread, the image freed at once. Here
' _ICON returns once the window's thread has set the icon, so the window has its big and small icons (Windows'
' WM_GETICON) as soon as _ICON returns. QB64pe at the reference only queues the change, so right after _ICON the
' icons may not be set yet, and the image may be read after _FREEIMAGE.
DECLARE DYNAMIC LIBRARY "user32"
    FUNCTION SendMessageA%& (BYVAL hwnd AS _OFFSET, BYVAL msg AS _UNSIGNED LONG, BYVAL wp AS _UNSIGNED _OFFSET, BYVAL lp AS _OFFSET)
END DECLARE
CONST WM_GETICON = &H7F, ICON_SMALL = 0, ICON_BIG = 1
DIM h AS _OFFSET, img AS LONG
SCREEN _NEWIMAGE(320, 200, 32)
_DELAY .5
_DEST _CONSOLE
h = _WINDOWHANDLE
img = _NEWIMAGE(32, 32, 32)
_DEST img
CLS , _RGB32(200, 40, 40)
_DEST _CONSOLE
_ICON img
_FREEIMAGE img
PRINT "big icon set when _ICON returns:"; SendMessageA(h, WM_GETICON, ICON_BIG, 0) <> 0
PRINT "small icon set when _ICON returns:"; SendMessageA(h, WM_GETICON, ICON_SMALL, 0) <> 0
SYSTEM
