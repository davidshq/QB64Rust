' Runs the tests of print_using.h; the exit code is the number of failed checks.
' The PRINT USING below never runs: it makes the build link libqb's PRINT USING (DEP_PRINT_USING).
$CONSOLE:ONLY
DECLARE LIBRARY "print_using"
    FUNCTION print_using_tests& ()
END DECLARE
IF 0 THEN PRINT USING "#"; 0
SYSTEM print_using_tests
