' Runs the tests of putimage.h; the exit code is the number of failed checks.
' The _PUTIMAGE below never runs: it makes the build link libqb's _PUTIMAGE (DEP_PUTIMAGE).
$CONSOLE:ONLY
DECLARE LIBRARY "putimage"
    FUNCTION putimage_tests& ()
END DECLARE
IF 0 THEN _PUTIMAGE
SYSTEM putimage_tests
