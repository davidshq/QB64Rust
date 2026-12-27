$CONSOLE:ONLY
' An array of a TYPE with a STRING member in COMMON, given bounds below.
TYPE t
    n AS STRING
END TYPE
COMMON v() AS t
DIM v(4) AS t
v(1).n = "a"
PRINT v(1).n
SYSTEM
