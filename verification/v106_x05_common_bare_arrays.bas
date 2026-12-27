$CONSOLE:ONLY
' A _BIT array and an array of a TYPE with a STRING member in COMMON, never given bounds.
TYPE t
    n AS STRING
END TYPE
COMMON b() AS _BIT, v() AS t
PRINT "compiled"
SYSTEM
