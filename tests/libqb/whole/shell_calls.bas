' Runs the tests of shell_calls.h; the exit code is the number of failed checks. The SHELL that never runs links
' libqb's shell code.
$CONSOLE:ONLY
DECLARE LIBRARY "shell_calls"
    FUNCTION shell_tests& ()
END DECLARE
IF 0 THEN SHELL _HIDE "x"
SYSTEM shell_tests
