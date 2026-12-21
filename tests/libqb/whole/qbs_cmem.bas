' Runs the tests of qbs_cmem.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "qbs_cmem"
    FUNCTION qbs_cmem_tests& ()
END DECLARE
SYSTEM qbs_cmem_tests
