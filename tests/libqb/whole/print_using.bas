' Runs the tests of print_using.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "print_using"
    FUNCTION print_using_tests& ()
END DECLARE
SYSTEM print_using_tests
