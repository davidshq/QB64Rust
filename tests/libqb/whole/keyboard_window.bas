' Runs the tests of keyboard_window.h in a program with a window; the exit code is the number of failed checks.
' The window must be up before the tests, since only a window with the focus takes keys. The summary goes to the
' console.
$CONSOLE
DECLARE LIBRARY "keyboard_window"
    FUNCTION keyboard_window_tests& ()
END DECLARE
DO: _LIMIT 100: LOOP UNTIL _SCREENEXISTS
SYSTEM keyboard_window_tests
