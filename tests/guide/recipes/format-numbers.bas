$CONSOLE:ONLY
DIM price AS DOUBLE, ratio AS SINGLE, n AS INTEGER

price = 1234.5
PRINT USING "Price:$$#,###.##"; price
PRINT USING "Two places:####.##"; 3.14159
ratio = 0.8765
PRINT USING "Done:###%"; ratio * 100

' A number with no space before it, and with leading zeros.
n = 7
PRINT "Level "; _TRIM$(STR$(n)); " of 20"
PRINT "File: save"; RIGHT$("000" + _TRIM$(STR$(n)), 3); ".dat"
SYSTEM
