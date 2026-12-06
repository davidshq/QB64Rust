$CONSOLE:ONLY
' Verification (modules, design B, measurement 2): a dotted DIM SHARED variable with AS, read and written in a SUB.
DIM SHARED Words.count AS LONG
Words.count = 2
Show
PRINT Words.count
SYSTEM

SUB Show
    PRINT Words.count
    Words.count = Words.count + 1
END SUB
