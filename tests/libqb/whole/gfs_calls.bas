' Runs the tests of gfs_calls.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "gfs_calls"
    FUNCTION gfs_calls_tests& ()
END DECLARE
SYSTEM gfs_calls_tests
