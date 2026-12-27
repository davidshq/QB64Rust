' Runs the tests of mouse_window.h in a program with a window; the exit code is the number of failed checks.
' The summary goes to the console.
$CONSOLE
DECLARE LIBRARY "mouse_window"
    FUNCTION mouse_window_tests& ()
END DECLARE
DO: _LIMIT 100: LOOP UNTIL _SCREENEXISTS
SYSTEM mouse_window_tests
