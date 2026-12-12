' Runs the tests of file_get_put.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "file_get_put"
    FUNCTION file_get_put_tests& ()
END DECLARE
SYSTEM file_get_put_tests
