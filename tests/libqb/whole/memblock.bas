' Runs the tests of memblock.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "memblock"
    FUNCTION memblock_tests& ()
END DECLARE
SYSTEM memblock_tests
