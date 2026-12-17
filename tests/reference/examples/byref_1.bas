$CONSOLE:ONLY
$EXTENSIONS:PARAMS

DIM total AS LONG, label AS STRING
total = 5
label = "count"
Bump BYREF total, label
PRINT label; total
END

SUB Bump (BYREF n AS LONG, s AS STRING)
    n = n + 1
    s = UCASE$(s)
    PRINT s; n
END SUB
