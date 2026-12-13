$CONSOLE:ONLY
' Verification (OpenSpec change console-without-window, design D6): 100 waits of 1 ms in a program with no
' window take under 0.6 seconds. On Windows the window code's start-up sets the timer to 1 ms, also in a
' console program; with Windows' default of 15.6 ms they take about 1.6 seconds. Windows only.
t# = TIMER(0.001)
FOR i = 1 TO 100
    _DELAY 0.001
NEXT
d# = TIMER(0.001) - t#
IF d# < 0 THEN d# = d# + 86400
PRINT d# < 0.6
SYSTEM
