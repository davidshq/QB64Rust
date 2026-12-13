' Runs the tests of printimage.h with the printer's stub; the exit code is the number of failed checks.
' It uses no printer word, so the build links the stub (no DEPENDENCY_PRINTER).
$CONSOLE:ONLY
DECLARE LIBRARY "printimage"
    FUNCTION printimage_tests& ()
END DECLARE
SYSTEM printimage_tests
