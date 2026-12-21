' Runs the tests of datetime.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "datetime"
    FUNCTION datetime_tests& ()
END DECLARE
SYSTEM datetime_tests
