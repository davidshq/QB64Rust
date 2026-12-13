' Runs the tests of icon.h in a program with a window; the exit code is the number of failed checks.
' The _ICON below never runs: it makes the build link the icon code (DEPENDENCY_ICON). The window must be up
' before the tests, since _ICON waits for the window's thread to answer. The summary goes to the console.
$CONSOLE
DECLARE LIBRARY "icon"
    FUNCTION icon_tests& ()
END DECLARE
IF 0 THEN _ICON
DO: _LIMIT 100: LOOP UNTIL _SCREENEXISTS
SYSTEM icon_tests
