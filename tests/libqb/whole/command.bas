' Runs the tests of command.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "command"
    FUNCTION command_tests& ()
END DECLARE
SYSTEM command_tests
