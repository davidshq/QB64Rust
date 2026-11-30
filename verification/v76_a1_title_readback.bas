$CONSOLE
' Verification (D-080, QB64pe commit 55a71ac61): _TITLE$ read back after _TITLE in a program with a window.
' QB64pe at the reference gives a string of the title's length whose bytes are not the title and change from run
' to run (tests\sandbox\README.md, "Not read back"), so its recording varies. Each value is printed with its
' length, and whether it is the title.
SCREEN _NEWIMAGE(320, 200, 32)
_DELAY .5
_DEST _CONSOLE
_TITLE "Probe title"
t$ = _TITLE$
PRINT "length:"; LEN(t$); " the title:"; t$ = "Probe title"
_TITLE ""
t$ = _TITLE$
PRINT "length:"; LEN(t$); " empty:"; t$ = ""
_TITLE "A longer title, read twice"
PRINT "read twice:"; _TITLE$ = "A longer title, read twice"; _TITLE$ = "A longer title, read twice"
SYSTEM
