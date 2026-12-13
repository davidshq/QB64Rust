' Runs the tests of draw.h; the exit code is the number of failed checks.
' The DRAW below never runs: it makes the build link libqb's DRAW (DEP_DRAW).
$CONSOLE:ONLY
DECLARE LIBRARY "draw"
    FUNCTION draw_tests& ()
END DECLARE
IF 0 THEN DRAW ""
SYSTEM draw_tests
