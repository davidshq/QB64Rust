$CONSOLE:ONLY
' Verification (modules, design B, measurement 3): a record variable Words with a field Tidy, and a FUNCTION Words.Tidy.
TYPE T
    Tidy AS INTEGER
END TYPE
DIM Words AS T
Words.Tidy = 5
PRINT Words.Tidy
SYSTEM

FUNCTION Words.Tidy
    Words.Tidy = 9
END FUNCTION
