' Runs the tests of colors.h; the exit code is the number of failed checks.
' The _RGB below never runs: it makes the build link libqb's color functions (DEP_COLORS).
$CONSOLE:ONLY
DECLARE LIBRARY "colors"
    FUNCTION colors_tests& ()
END DECLARE
IF 0 THEN c~& = _RGB(0, 0, 0)
SYSTEM colors_tests
