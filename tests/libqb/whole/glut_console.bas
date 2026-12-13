' Runs the tests of glut_console.h; the exit code is the number of failed checks.
' A program without a window, so the build links the console stand-ins in place of glut-emu.o.
$CONSOLE:ONLY
DECLARE LIBRARY "glut_console"
    FUNCTION glut_console_tests& ()
END DECLARE
SYSTEM glut_console_tests
