$CONSOLE:ONLY
' A variable of a TYPE with a STRING member in COMMON.
TYPE t
    n AS STRING
END TYPE
COMMON v AS t
v.n = "a"
PRINT v.n
SYSTEM
