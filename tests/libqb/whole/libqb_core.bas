' Runs the tests of libqb_core.h; the exit code is the number of failed checks.
' The _LOADFONT below never runs: it makes the build link the font code (DEPENDENCY_LOADFONT).
$CONSOLE:ONLY
DECLARE LIBRARY "libqb_core"
    FUNCTION libqb_core_tests& ()
END DECLARE
IF 0 THEN f& = _LOADFONT("", 16)
SYSTEM libqb_core_tests
