' Runs the tests of drawing.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "drawing"
    FUNCTION drawing_tests& ()
END DECLARE
SYSTEM drawing_tests
