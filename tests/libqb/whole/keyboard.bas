' Runs the tests of keyboard_test.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "keyboard_test"
    FUNCTION keyboard_tests& ()
END DECLARE
SYSTEM keyboard_tests
