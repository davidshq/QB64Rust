$CONSOLE
$SCREENHIDE
' Verification (D-093, QB64pe commit 6e5b92657): in SCREEN 0 with _BLINK OFF, COLOR takes a background of 8 to 15
' as a bright background. The program reads back the attribute byte with SCREEN(row, column, 1) after PRINT, after
' CLS and on the line cleared by a scroll. QB64pe at the reference keeps only the background's low 3 bits, so
' COLOR 7, 12 gives 71 (background 4). A foreground of 16 to 31 still sets bit 7, and with _BLINK ON nothing
' changes.
SCREEN 0
_BLINK OFF
COLOR 7, 12: LOCATE 1, 1: PRINT "a";
a1 = SCREEN(1, 1, 1)
bg = _BACKGROUNDCOLOR
COLOR 20, 1: LOCATE 1, 2: PRINT "b";
a2 = SCREEN(1, 2, 1)
_BLINK ON
COLOR 7, 12: LOCATE 1, 3: PRINT "c";
a3 = SCREEN(1, 3, 1)
_BLINK OFF
COLOR 14, 9: CLS
a4 = SCREEN(1, 1, 1)
COLOR 7, 13: VIEW PRINT 1 TO 5: LOCATE 5, 1: PRINT "z": PRINT "y";
a5 = SCREEN(5, 2, 1)
_DEST _CONSOLE
PRINT "COLOR 7, 12, blink off:"; a1; "background"; bg
PRINT "COLOR 20, 1, blink off:"; a2
PRINT "COLOR 7, 12, blink on:"; a3
PRINT "CLS after COLOR 14, 9:"; a4
PRINT "line cleared by a scroll, COLOR 7, 13:"; a5
SYSTEM
