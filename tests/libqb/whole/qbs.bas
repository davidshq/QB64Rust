' Runs the tests of qbs.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "qbs"
    FUNCTION qbs_tests& ()
END DECLARE
SYSTEM qbs_tests
