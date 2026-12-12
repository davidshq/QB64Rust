' Runs the tests of input.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "input"
    FUNCTION input_tests& ()
END DECLARE
SYSTEM input_tests
