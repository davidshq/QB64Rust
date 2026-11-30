$CONSOLE:ONLY
' Verification (D-083, QB64pe commit c0dfe26ef): TIMER with an accuracy finer than .001 reads microseconds. Of 50
' reads of TIMER(.000001), 1 ms apart, the program counts those that are not a whole number of milliseconds.
' QB64pe at the reference counts none. TIMER(.001) and TIMER stay whole milliseconds, and TIMER(0) and TIMER(-1)
' are still error 5.
ON ERROR GOTO handler
DIM t AS DOUBLE, ms AS DOUBLE, i AS LONG, finer AS LONG, whole AS LONG
FOR i = 1 TO 50
    t = TIMER(.000001)
    ms = t * 1000
    IF ABS(ms - INT(ms + .5)) > .0005 THEN finer = finer + 1
    _DELAY .001
NEXT
PRINT "TIMER(.000001) finer than 1 ms:"; finer > 0
FOR i = 1 TO 50
    t = TIMER(.001)
    ms = t * 1000
    IF ABS(ms - INT(ms + .5)) > .0005 THEN whole = whole + 1
NEXT
PRINT "TIMER(.001) not whole ms:"; whole
t = TIMER
PRINT "TIMER in a day:"; t >= 0 AND t < 86400
t = TIMER(0)
PRINT "after TIMER(0):"; t
t = TIMER(-1)
PRINT "after TIMER(-1):"; t
SYSTEM

handler:
PRINT "error"; ERR
RESUME NEXT
