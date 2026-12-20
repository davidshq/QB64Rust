' Runs the tests of qbs_str.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "qbs_str"
    FUNCTION qbs_str_tests& ()
END DECLARE
SYSTEM qbs_str_tests
