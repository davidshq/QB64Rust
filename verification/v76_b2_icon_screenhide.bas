$SCREENHIDE
$CONSOLE
' Verification (D-082): _ICON in a $SCREENHIDE program, before any window is shown, with no argument and with an
' image freed at once. The program goes on after each, as in QB64pe at the reference. QB64Rust's first form of
' D-082 waited here for a main loop that does not run yet, and never returned (2026-11-29).
_DEST _CONSOLE
PRINT "before _ICON"
_ICON
img& = _NEWIMAGE(32, 32, 32)
_ICON img&
_FREEIMAGE img&
PRINT "after _ICON"
SYSTEM
