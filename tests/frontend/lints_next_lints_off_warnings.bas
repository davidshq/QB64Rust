' TEST: warnings
' The edition `qb64pe` gives neither `power-chain` nor `computed-equality`.
$CONSOLE:ONLY
x# = .1: y# = .2
PRINT 2 ^ 3 ^ 2
IF x# + y# = .3 THEN PRINT "sum"
