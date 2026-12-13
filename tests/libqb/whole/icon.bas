' Runs the tests of icon.h in a program without a window; the exit code is the number of failed checks.
' The _ICON below never runs: it makes the build link the icon code (DEPENDENCY_ICON).
$CONSOLE:ONLY
DECLARE LIBRARY "icon"
    FUNCTION icon_tests& ()
END DECLARE
IF 0 THEN _ICON
SYSTEM icon_tests
