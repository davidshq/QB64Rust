' Runs the tests of images.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "images"
    FUNCTION images_tests& ()
END DECLARE
SYSTEM images_tests
