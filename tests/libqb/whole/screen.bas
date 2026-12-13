' Runs the tests of screen.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "screen"
    FUNCTION screen_tests& ()
END DECLARE
SYSTEM screen_tests
