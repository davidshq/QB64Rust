' Runs the tests of hardware_rendering.h in a program with a window; the exit code is the number of failed checks.
' The tests change the display order and make hardware images while the window's thread draws, as a program does.
' The summary goes to the console.
$CONSOLE
DECLARE LIBRARY "hardware_rendering"
    FUNCTION hardware_rendering_tests& ()
END DECLARE
DO: _LIMIT 100: LOOP UNTIL _SCREENEXISTS
SYSTEM hardware_rendering_tests
