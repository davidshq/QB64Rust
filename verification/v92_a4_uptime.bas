$CONSOLE:ONLY
' Verification (OpenSpec change console-without-window, design D6): _UPTIME in a program with no window, by
' ranges. libqb counts it from the window code's start-up, which a console program also runs.
u# = _UPTIME
PRINT u# >= 0 AND u# < 60
_DELAY 0.5
d# = _UPTIME - u#
PRINT d# >= 0.4 AND d# <= 2
SYSTEM
