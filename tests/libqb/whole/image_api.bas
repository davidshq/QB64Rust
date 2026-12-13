' Runs the tests of image_api.h; the exit code is the number of failed checks.
$CONSOLE:ONLY
DECLARE LIBRARY "image_api"
    FUNCTION image_api_tests& ()
END DECLARE
SYSTEM image_api_tests
