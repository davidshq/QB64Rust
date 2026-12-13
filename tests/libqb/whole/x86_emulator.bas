' Runs the tests of x86_emulator.h; the exit code is the number of failed checks.
' The CALL ABSOLUTE below never runs: it makes the build link the emulator (DEP_CALL_ABSOLUTE).
$CONSOLE:ONLY
DECLARE LIBRARY "x86_emulator"
    FUNCTION x86_emulator_tests& ()
END DECLARE
IF 0 THEN CALL ABSOLUTE(0)
SYSTEM x86_emulator_tests
