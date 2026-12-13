' Runs the tests of input.h; the exit code is the number of failed checks.
' The INPUT below never runs: it makes the build link libqb's INPUT (DEP_INPUT).
$CONSOLE:ONLY
DECLARE LIBRARY "input"
    FUNCTION input_tests& ()
END DECLARE
IF 0 THEN INPUT s$
SYSTEM input_tests
