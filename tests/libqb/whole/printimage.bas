' Runs the tests of printimage.h with the printer code; the exit code is the number of failed checks.
' The _PRINTIMAGE below never runs: it makes the build link the printer code (DEPENDENCY_PRINTER).
$CONSOLE:ONLY
DECLARE LIBRARY "printimage"
    FUNCTION printimage_tests& ()
END DECLARE
IF 0 THEN _PRINTIMAGE 0
SYSTEM printimage_tests
