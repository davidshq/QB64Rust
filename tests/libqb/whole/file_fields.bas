' Runs the tests of file_fields.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "file_fields"
    FUNCTION file_fields_tests& ()
END DECLARE
SYSTEM file_fields_tests
