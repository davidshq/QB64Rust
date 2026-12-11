' Runs the tests of x86_emulator.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "x86_emulator"
    FUNCTION x86_emulator_tests& ()
END DECLARE
SYSTEM x86_emulator_tests
