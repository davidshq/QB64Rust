$CONSOLE:ONLY
' An array of fixed-length strings in COMMON, given bounds below.
COMMON fs() AS STRING * 4
DIM fs(2) AS STRING * 4
fs(1) = "abcd"
PRINT fs(1)
SYSTEM
