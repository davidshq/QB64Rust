' Runs the tests of fonts.h; the exit code is the number of failed checks.
' The _LOADFONT below never runs: it makes the build link libqb's font loader (DEPENDENCY_LOADFONT).
$CONSOLE:ONLY
DECLARE LIBRARY "fonts"
    FUNCTION fonts_tests& ()
END DECLARE
IF 0 THEN f& = _LOADFONT("", 8)
SYSTEM fonts_tests
