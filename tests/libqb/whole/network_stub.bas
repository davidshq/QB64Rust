' Runs the tests of network.h without the sockets; the exit code is the number of failed checks.
' It uses no network word, so the build uses libqb without the sockets (no DEPENDENCY_SOCKETS).
$CONSOLE:ONLY
DECLARE LIBRARY "network"
    FUNCTION network_tests& ()
END DECLARE
SYSTEM network_tests
