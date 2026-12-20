' Runs the tests of hexoctbin.h; the exit code is the number of failed checks.
' The HEX$ below never runs: it makes the build link hexoctbin.cpp.
$CONSOLE:ONLY
DECLARE LIBRARY "hexoctbin"
    FUNCTION hexoctbin_tests& ()
END DECLARE
IF 0 THEN PRINT HEX$(1)
SYSTEM hexoctbin_tests
