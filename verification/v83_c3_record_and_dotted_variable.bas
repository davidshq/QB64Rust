$CONSOLE:ONLY
' Verification (modules, design B, measurement 3): a record variable Words, and a dotted name Words.Total that is no field of it.
TYPE T
    Tidy AS INTEGER
END TYPE
DIM Words AS T
Words.Tidy = 5
Words.Total = 3
PRINT Words.Tidy; Words.Total
SYSTEM
