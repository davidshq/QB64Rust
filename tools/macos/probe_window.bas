' A window program for the macOS probe (openspec change m8-macos, task 1.3): draws in SCREEN 13, plays a PLAY
' at volume 0 in the window, and saves its screen with _SAVEIMAGE as screen13.png beside itself, which
' macos-suites.yml keeps. The picture should show a white frame, a red box, a yellow circle and the text.
SCREEN 13
LINE (0, 0)-(319, 199), 15, B
LINE (20, 20)-(120, 80), 4, BF
CIRCLE (220, 100), 40, 14
LOCATE 20, 3: PRINT "QB64 on macOS"
t# = TIMER(.001)
PLAY "V0 T240 L8 CDEFGAB"
played# = TIMER(.001) - t#
_SAVEIMAGE "screen13.png"
OPEN "probe_window.txt" FOR OUTPUT AS #1
PRINT #1, "PLAY held the program (over 0.5 s): "; played# > .5
PRINT #1, "screen13.png written: "; _FILEEXISTS("screen13.png")
CLOSE #1
SYSTEM
