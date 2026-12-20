' Runs the tests of maptriangle.h; the exit code is the number of failed checks.
' The _DEPTHBUFFER below never runs: it makes the build link libqb's graphics.cpp.
$CONSOLE:ONLY
DECLARE LIBRARY "maptriangle"
    FUNCTION maptriangle_tests& ()
END DECLARE
IF 0 THEN _DEPTHBUFFER _CLEAR
SYSTEM maptriangle_tests
