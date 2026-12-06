$CONSOLE:ONLY
' Verification (modules, design B, measurement 3): a FUNCTION Words.Tidy, and a SUB with a local record Words that has a field Tidy.
TYPE T
    Tidy AS INTEGER
END TYPE
PRINT Words.Tidy
Show
SYSTEM

SUB Show
    DIM Words AS T
    Words.Tidy = 5
    PRINT Words.Tidy
END SUB

FUNCTION Words.Tidy
    Words.Tidy = 9
END FUNCTION
