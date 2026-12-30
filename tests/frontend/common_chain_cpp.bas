' TEST: cpp
' What a program with COMMON saves for CHAIN (chain.txt) and reads at its start (inpchain.txt): a number, a string, a
' fixed-length string, an array of numbers, one of strings, and one that never gets bounds.
$CONSOLE:ONLY
COMMON n AS LONG, s AS STRING, fx AS STRING * 5
COMMON a() AS INTEGER, st() AS STRING, bare() AS LONG
DIM a(1 TO 2, 3) AS INTEGER, st(2) AS STRING
