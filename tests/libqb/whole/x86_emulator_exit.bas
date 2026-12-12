' Runs code that ends on a zero byte (x86_emulator_exit.h); the emulator ends the program with exit code 37.
' The CALL ABSOLUTE below never runs: it makes the build link the emulator (DEP_CALL_ABSOLUTE).
$CONSOLE:ONLY
DECLARE LIBRARY "x86_emulator_exit"
    FUNCTION x86_emulator_exit_test& ()
END DECLARE
IF 0 THEN CALL ABSOLUTE(0)
SYSTEM x86_emulator_exit_test
