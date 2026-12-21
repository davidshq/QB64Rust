' Runs the tests of string_functions.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "string_functions"
    FUNCTION string_functions_tests& ()
END DECLARE
SYSTEM string_functions_tests
