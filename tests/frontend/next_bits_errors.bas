' TEST: check-fail-next
' Fractions for the operators on bits, signs before a string, and exit codes, in the edition `next` (`next-numbers`).
$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
DIM d AS DOUBLE, ready AS LONG, flags AS LONG, k AS LONG, s AS STRING
IF d OR ready THEN PRINT
IF flags AND 2 ^ k THEN PRINT
IF flags AND 3 ^ k THEN PRINT
PRINT flags XOR .5; NOT d; d + 1 EQV 3; 1 IMP k / 2
PRINT +"a"
PRINT -s
PRINT "a" + - -"b"
PRINT "a" + +s
SYSTEM 4294967299
END d
' These are fine.
IF d THEN PRINT d _ANDALSO 1; _NEGATE d; 1E3 AND 7; +5; 5 + +3
IF d <> 0 OR ready THEN PRINT flags AND _SHL(1, k)
