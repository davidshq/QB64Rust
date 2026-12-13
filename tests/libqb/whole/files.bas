' Runs the tests of files.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "files"
    FUNCTION files_tests& ()
END DECLARE
SYSTEM files_tests
