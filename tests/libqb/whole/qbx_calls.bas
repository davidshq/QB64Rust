' Runs the tests of qbx_calls.h; the exit code is the number of failed checks. Before them it checks itself what needs a
' program: two TIMER events at once, and CLEAR.
$CONSOLE:ONLY
DECLARE LIBRARY "qbx_calls"
    SUB qbx_check (what AS STRING, BYVAL got AS LONG, BYVAL want AS LONG)
    FUNCTION qbx_tests& ()
END DECLARE
DIM SHARED fast AS LONG, slow AS LONG

t1& = _FREETIMER
t2& = _FREETIMER
ON TIMER(t1&, .02) count_fast
ON TIMER(t2&, .1) count_slow
TIMER(t1&) ON
TIMER(t2&) ON
start# = TIMER(.001)
DO: _LIMIT 200: LOOP UNTIL slow >= 3 OR TIMER(.001) - start# > 20
TIMER(t1&) OFF
TIMER(t2&) OFF
qbx_check "TIMER: the slow one came" + CHR$(0), slow >= 3, -1
qbx_check "TIMER: the fast one came more often" + CHR$(0), fast > slow, -1

REDIM numbers(3 TO 9) AS LONG
REDIM words(1 TO 4) AS STRING
DIM pair AS STRING, n AS LONG
pair = "text": n = 7: words(2) = "two": numbers(5) = 55
CLEAR
qbx_check "CLEAR: a string" + CHR$(0), LEN(pair), 0
qbx_check "CLEAR: a number" + CHR$(0), n, 0
REDIM words(1 TO 4) AS STRING
qbx_check "CLEAR: an array's string" + CHR$(0), LEN(words(2)), 0
SYSTEM qbx_tests

SUB count_fast
    fast = fast + 1
END SUB

SUB count_slow
    slow = slow + 1
END SUB
