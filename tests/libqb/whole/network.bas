' Runs the tests of network.h with the sockets; the exit code is the number of failed checks.
' The _OPENCLIENT below never runs: it makes the build use libqb with the sockets (DEPENDENCY_SOCKETS).
$CONSOLE:ONLY
DECLARE LIBRARY "network"
    FUNCTION network_tests& ()
END DECLARE
IF 0 THEN c& = _OPENCLIENT("")
SYSTEM network_tests
