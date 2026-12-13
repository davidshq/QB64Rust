' Runs the tests of graphics_get_put.h; the exit code is the number of failed checks.
' The GET below never runs: it makes the build link libqb's graphics GET and PUT (DEP_GRAPHICS_GET_PUT).
$CONSOLE:ONLY
DECLARE LIBRARY "graphics_get_put"
    FUNCTION graphics_get_put_tests& ()
END DECLARE
DIM a(0) AS INTEGER
IF 0 THEN GET (0, 0)-(0, 0), a()
SYSTEM graphics_get_put_tests
