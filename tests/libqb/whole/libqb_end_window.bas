' Runs END in a program with a window (libqb_end_window.h); the program ends with exit code 37.
DECLARE LIBRARY "libqb_end_window"
    FUNCTION libqb_end_window_test& ()
END DECLARE
SYSTEM libqb_end_window_test
