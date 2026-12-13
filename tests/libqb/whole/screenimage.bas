' Runs the tests of screenimage.h; the exit code is the number of failed checks.
' The _SCREENIMAGE below never runs: it makes the build link the screen image code (DEPENDENCY_SCREENIMAGE).
$CONSOLE:ONLY
DECLARE LIBRARY "screenimage"
    FUNCTION screenimage_tests& ()
END DECLARE
IF 0 THEN i& = _SCREENIMAGE
SYSTEM screenimage_tests
