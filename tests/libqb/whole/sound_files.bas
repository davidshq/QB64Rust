$CONSOLE:ONLY
' Runs the tests of sound_files.h; the exit code is the number of failed checks.
DECLARE LIBRARY "sound_files"
    FUNCTION sound_files_tests& ()
END DECLARE
DIM failed AS LONG
' A sound word, so that the program links libqb's audio engine.
_SNDCLOSE 0
failed = sound_files_tests
' The engine frees a closed sound, and lets go of its file, a moment later.
_DELAY .2
IF _FILEEXISTS("sound_files_test.tmp") THEN KILL "sound_files_test.tmp"
SYSTEM failed
