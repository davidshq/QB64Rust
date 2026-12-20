' Runs the tests of error_handle.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "error_handle"
    FUNCTION error_handle_tests& ()
END DECLARE
SYSTEM error_handle_tests
