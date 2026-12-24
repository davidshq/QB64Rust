' Runs the tests of qbs_tostr.h; the exit code is the number of failed checks.
' The _TOSTR$ below never runs: it makes the build link libqb's _TOSTR$ (DEP_TOSTR).
$CONSOLE:ONLY
DECLARE LIBRARY "qbs_tostr"
    FUNCTION qbs_tostr_tests& ()
END DECLARE
IF 0 THEN PRINT _TOSTR$(1)
SYSTEM qbs_tostr_tests
