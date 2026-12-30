' TEST: warnings-next
' The lints of the edition `next`: a chain of powers, and equality of a computed fraction (`next-numbers`).
$CONSOLE:ONLY
DIM x AS DOUBLE, y AS DOUBLE, s AS SINGLE, n AS LONG
CONST chained = 2 ^ 3 ^ 2
CONST grouped = (2 ^ 3) ^ 2, half = 1 / 2
x = .1: y = .2: s = 2.1: n = 3
' One warning for each chain.
PRINT 2 ^ 3 ^ 2; x ^ y ^ 2 ^ n; chained; grouped
PRINT (n ^ 2 ^ 2) ^ 2; 2 ^ -n ^ 2
PRINT (2 ^ 3) ^ 2; 2 ^ (3 ^ 2); 2 ^ n * 3 ^ n
' One side is computed.
IF x + y = .3 THEN PRINT "sum"
IF .3 <> (x + y) THEN PRINT "different"
IF SQR(x) = y THEN PRINT "root"
IF n / 3 = x THEN PRINT "quotient"
PRINT -(x * y) = y; x * y = half
' No warning: a value that was stored, a whole number written on the other side, and whole numbers.
IF s = 2.1 THEN PRINT "stored"
IF x = y THEN PRINT "same"
IF x - y = 0 THEN PRINT "zero"
IF x * 10 = 1 THEN PRINT "one"
IF n + 1 = 4 THEN PRINT "four"
IF INT(x + y) = n THEN PRINT "whole"
IF x + y < .3 THEN PRINT "less"
