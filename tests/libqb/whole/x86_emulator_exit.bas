' Runs code that ends on a zero byte (x86_emulator_exit.h); the emulator ends the program with exit code 37.
$CONSOLE:ONLY
DECLARE LIBRARY "x86_emulator_exit"
    FUNCTION x86_emulator_exit_test& ()
END DECLARE
SYSTEM x86_emulator_exit_test
