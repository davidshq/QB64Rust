' Runs the tests of hardware_rendering.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "hardware_rendering"
    FUNCTION hardware_rendering_tests& ()
END DECLARE
SYSTEM hardware_rendering_tests
